use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use luna_win_core::{
    AudioOrigin, CaptionState, CaptionStateEffect, CommunityApi, CommunityError, IPCCodec,
    IPCFrameDecoder, IPCMessageType, StartFrame, WorkspaceConfig, COMMUNITY_WS_CHUNK_BYTES,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::sync::{broadcast, mpsc, Mutex};
use tokio_tungstenite::tungstenite::Message;
use zeroize::{Zeroize, Zeroizing};

use crate::win_sec::KillOnCloseJob;

static HELPER_SEQ: AtomicU64 = AtomicU64::new(1);
const MAX_RPC_LINE_BYTES: usize = 1024 * 1024; // 1 MiB

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CaptionView {
    pub text: String,
    pub confirmed: String,
    pub draft: String,
}

impl From<&luna_win_core::LiveCaption> for CaptionView {
    fn from(c: &luna_win_core::LiveCaption) -> Self {
        Self {
            text: c.text.clone(),
            confirmed: c.confirmed_prefix().to_string(),
            draft: c.draft().to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceSnapshot {
    pub phase: String,
    pub address: String,
    pub provider: String,
    pub source: String,
    pub target: String,
    pub audio_source: String,
    pub subtitle_display: String,
    pub input_wav: Option<String>,
    pub muted: bool,
    pub running_sample: bool,
    pub finished: bool,
    pub received_audio_chunks: usize,
    pub original: CaptionView,
    pub translation: CaptionView,
    pub error: Option<String>,
    pub config: Option<WorkspaceConfig>,
}

impl Default for WorkspaceSnapshot {
    fn default() -> Self {
        Self {
            phase: "disconnected".into(),
            address: "http://localhost:8088".into(),
            provider: String::new(),
            source: "zh".into(),
            target: "en".into(),
            audio_source: "microphone".into(),
            subtitle_display: "bilingual".into(),
            input_wav: None,
            muted: false,
            running_sample: false,
            finished: false,
            received_audio_chunks: 0,
            original: CaptionView {
                text: String::new(),
                confirmed: String::new(),
                draft: String::new(),
            },
            translation: CaptionView {
                text: String::new(),
                confirmed: String::new(),
                draft: String::new(),
            },
            error: None,
            config: None,
        }
    }
}

struct ActiveSession {
    stop_tx: Option<mpsc::Sender<()>>,
    cancel_tx: Option<tokio::sync::oneshot::Sender<()>>,
    mute_tx: Option<mpsc::UnboundedSender<bool>>,
}

struct DaemonInner {
    snapshot: WorkspaceSnapshot,
    api: Option<CommunityApi>,
    token: Option<Zeroizing<String>>,
    active: Option<ActiveSession>,
    connect_seq: u64,
    fake_audio: bool,
    helper_path: Option<PathBuf>,
    events_tx: broadcast::Sender<WorkspaceSnapshot>,
    job: Option<Arc<KillOnCloseJob>>,
}

impl DaemonInner {
    fn emit(&self) {
        let _ = self.events_tx.send(self.snapshot.clone());
    }

    fn clear_captions(&mut self) {
        self.snapshot.original = CaptionView {
            text: String::new(),
            confirmed: String::new(),
            draft: String::new(),
        };
        self.snapshot.translation = CaptionView {
            text: String::new(),
            confirmed: String::new(),
            draft: String::new(),
        };
        self.snapshot.received_audio_chunks = 0;
        self.snapshot.finished = false;
    }

    fn busy(&self) -> bool {
        matches!(self.snapshot.phase.as_str(), "starting" | "streaming" | "finishing")
    }
}

#[derive(Clone)]
pub struct DaemonState {
    inner: Arc<Mutex<DaemonInner>>,
}

impl DaemonState {
    pub fn new(fake_audio: bool, helper_path: Option<PathBuf>) -> Self {
        let (events_tx, _) = broadcast::channel(128);
        let job = match KillOnCloseJob::new() {
            Ok(j) => Some(Arc::new(j)),
            Err(e) => {
                eprintln!("[luna-community-daemon] warning: KillOnCloseJob unavailable: {e}");
                None
            }
        };
        Self {
            inner: Arc::new(Mutex::new(DaemonInner {
                snapshot: WorkspaceSnapshot::default(),
                api: None,
                token: None,
                active: None,
                connect_seq: 0,
                fake_audio,
                helper_path,
                events_tx,
                job,
            })),
        }
    }

    pub async fn snapshot(&self) -> WorkspaceSnapshot {
        self.inner.lock().await.snapshot.clone()
    }

    pub async fn subscribe(&self) -> (WorkspaceSnapshot, broadcast::Receiver<WorkspaceSnapshot>) {
        let guard = self.inner.lock().await;
        (guard.snapshot.clone(), guard.events_tx.subscribe())
    }

    pub async fn handle_command(&self, cmd: &Value) -> Value {
        let op = cmd.get("cmd").and_then(Value::as_str).unwrap_or("");
        match op {
            "status" | "ping" => {
                let snap = self.snapshot().await;
                json!({ "ok": true, "state": snap })
            }
            "connect" => {
                let address = cmd
                    .get("address")
                    .or_else(|| cmd.get("url"))
                    .and_then(Value::as_str)
                    .unwrap_or("http://localhost:8088")
                    .to_string();
                let password = Zeroizing::new(
                    cmd.get("password")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                );

                // Validate URL BEFORE storing in snapshot or broadcasting to subscribers.
                let api = match CommunityApi::new(&address) {
                    Ok(a) => a,
                    Err(e) => {
                        drop(password);
                        let mut g = self.inner.lock().await;
                        if g.snapshot.phase == "disconnected" {
                            g.snapshot.error = Some(e.to_string());
                            g.emit();
                        }
                        return json!({ "ok": false, "error": e.to_string(), "state": g.snapshot });
                    }
                };
                let sanitized_address = api.base_url().to_string();

                let my_seq = {
                    let mut g = self.inner.lock().await;
                    if g.snapshot.phase != "disconnected" {
                        drop(password);
                        return json!({ "ok": false, "error": "Already connected or connecting.", "state": g.snapshot });
                    }
                    g.connect_seq = g.connect_seq.wrapping_add(1);
                    g.snapshot.address = sanitized_address;
                    g.snapshot.phase = "connecting".into();
                    g.snapshot.error = None;
                    g.emit();
                    g.connect_seq
                };

                let res = api.connect(&password).await;
                drop(password);

                match res {
                    Ok((config, token)) => {
                        let mut g = self.inner.lock().await;
                        // Abort stale login completion if `disconnect` or a newer `connect` superseded us.
                        if g.connect_seq != my_seq || g.snapshot.phase != "connecting" {
                            drop(token);
                            return json!({ "ok": false, "error": "Connection attempt was cancelled.", "state": g.snapshot });
                        }
                        let preferred = config.preferred_provider_id();
                        let (src, tgt) = config.initial_language_pair(Some(&preferred));
                        g.api = Some(api);
                        g.token = Some(token);
                        g.snapshot.config = Some(config);
                        g.snapshot.provider = preferred;
                        g.snapshot.source = src;
                        g.snapshot.target = tgt;
                        g.snapshot.phase = "ready".into();
                        g.snapshot.error = None;
                        g.emit();
                        json!({ "ok": true, "state": g.snapshot })
                    }
                    Err(e) => {
                        let mut g = self.inner.lock().await;
                        if g.connect_seq == my_seq && g.snapshot.phase == "connecting" {
                            g.snapshot.phase = "disconnected".into();
                            g.snapshot.error = Some(e.to_string());
                            g.emit();
                        }
                        json!({ "ok": false, "error": e.to_string(), "state": g.snapshot })
                    }
                }
            }
            "disconnect" => {
                let mut g = self.inner.lock().await;
                if g.busy() {
                    return json!({ "ok": false, "error": "Stop the active session before disconnecting.", "state": g.snapshot });
                }
                // Bump connect_seq so any in-flight `connect` cannot revive credentials after disconnect.
                g.connect_seq = g.connect_seq.wrapping_add(1);
                g.api = None;
                g.token = None;
                g.snapshot.config = None;
                g.snapshot.provider.clear();
                g.snapshot.input_wav = None;
                g.snapshot.error = None;
                g.snapshot.phase = "disconnected".into();
                g.clear_captions();
                g.emit();
                json!({ "ok": true, "state": g.snapshot })
            }
            "configure" => {
                let mut g = self.inner.lock().await;
                if let Some(display) = cmd.get("subtitleDisplay").and_then(Value::as_str) {
                    if matches!(display, "bilingual" | "translationOnly") {
                        g.snapshot.subtitle_display = display.to_string();
                    } else {
                        return json!({ "ok": false, "error": format!("invalid subtitleDisplay '{display}'"), "state": g.snapshot });
                    }
                }
                if !g.busy() {
                    if let Some(audio_src) = cmd.get("audioSource").and_then(Value::as_str) {
                        if matches!(audio_src, "mic" | "microphone") {
                            g.snapshot.audio_source = "microphone".into();
                        } else if matches!(audio_src, "system" | "systemAudio") {
                            g.snapshot.audio_source = "systemAudio".into();
                        } else {
                            return json!({ "ok": false, "error": format!("invalid audioSource '{audio_src}' (expected mic/microphone or system/systemAudio)"), "state": g.snapshot });
                        }
                    }
                    if let Some(provider) = cmd.get("provider").and_then(Value::as_str) {
                        g.snapshot.provider = provider.to_string();
                        if let Some(cfg) = &g.snapshot.config {
                            let (s, t) = cfg.clamped_language_pair(provider, &g.snapshot.source, &g.snapshot.target);
                            g.snapshot.source = s;
                            g.snapshot.target = t;
                        }
                    }
                    if let Some(src) = cmd.get("source").and_then(Value::as_str) {
                        g.snapshot.source = src.to_string();
                        if g.snapshot.target == src {
                            let next = g.snapshot.config.as_ref().and_then(|c| {
                                c.target_languages(&g.snapshot.provider)
                                    .iter()
                                    .find(|t| t.as_str() != src)
                                    .cloned()
                            });
                            g.snapshot.target = next.unwrap_or_default();
                        }
                    }
                    if let Some(tgt) = cmd.get("target").and_then(Value::as_str) {
                        g.snapshot.target = tgt.to_string();
                    }
                    if cmd.get("clearInputWav").and_then(Value::as_bool) == Some(true) {
                        g.snapshot.input_wav = None;
                    } else if let Some(wav_val) = cmd.get("inputWav") {
                        g.snapshot.input_wav = wav_val.as_str().filter(|s| !s.is_empty()).map(str::to_string);
                    }
                }
                g.emit();
                json!({ "ok": true, "state": g.snapshot })
            }
            "mute" => {
                let mut g = self.inner.lock().await;
                let next = if let Some(v) = cmd.get("muted").and_then(Value::as_bool) {
                    v
                } else {
                    !g.snapshot.muted
                };
                g.snapshot.muted = next;
                if let Some(ref active) = g.active {
                    if let Some(ref mtx) = active.mute_tx {
                        let _ = mtx.send(next);
                    }
                }
                g.emit();
                json!({ "ok": true, "state": g.snapshot })
            }
            "start" => {
                let sample = cmd.get("sample").and_then(Value::as_bool).unwrap_or(false);
                let (api, token, provider, source, target, audio_source, input_wav, muted, fake_audio, helper_path, job) = {
                    let mut g = self.inner.lock().await;
                    if g.snapshot.phase != "ready" {
                        return json!({ "ok": false, "error": "Workspace is not ready.", "state": g.snapshot });
                    }
                    if sample && g.snapshot.provider != "demo" {
                        return json!({ "ok": false, "error": "Sample run requires the demo provider.", "state": g.snapshot });
                    }
                    if g.snapshot.provider.is_empty() || g.snapshot.source == g.snapshot.target {
                        return json!({ "ok": false, "error": "Select a provider and two distinct languages.", "state": g.snapshot });
                    }
                    let (Some(api), Some(token)) = (g.api.clone(), g.token.clone()) else {
                        return json!({ "ok": false, "error": "Not connected.", "state": g.snapshot });
                    };
                    g.snapshot.phase = "starting".into();
                    g.snapshot.running_sample = sample;
                    g.snapshot.error = None;
                    g.clear_captions();
                    g.emit();
                    (
                        api,
                        token,
                        g.snapshot.provider.clone(),
                        g.snapshot.source.clone(),
                        g.snapshot.target.clone(),
                        g.snapshot.audio_source.clone(),
                        g.snapshot.input_wav.clone(),
                        g.snapshot.muted,
                        g.fake_audio,
                        g.helper_path.clone(),
                        g.job.clone(),
                    )
                };

                let (stop_tx, stop_rx) = mpsc::channel::<()>(1);
                let (cancel_tx, cancel_rx) = tokio::sync::oneshot::channel::<()>();
                let (mute_tx, mute_rx) = mpsc::unbounded_channel::<bool>();

                {
                    let mut g = self.inner.lock().await;
                    g.active = Some(ActiveSession {
                        stop_tx: Some(stop_tx),
                        cancel_tx: Some(cancel_tx),
                        mute_tx: Some(mute_tx),
                    });
                }

                let state = self.clone();
                tokio::spawn(async move {
                    let res = run_session(
                        state.clone(),
                        api,
                        token,
                        provider,
                        source,
                        target,
                        audio_source,
                        input_wav,
                        sample,
                        muted,
                        fake_audio,
                        helper_path,
                        job,
                        stop_rx,
                        cancel_rx,
                        mute_rx,
                    )
                    .await;
                    let mut g = state.inner.lock().await;
                    g.active = None;
                    g.snapshot.running_sample = false;
                    match res {
                        Ok(()) => {
                            g.snapshot.finished = true;
                        }
                        Err(SessionEnd::Cancelled) => {}
                        Err(SessionEnd::Failed(err)) => {
                            g.snapshot.error = Some(err);
                        }
                    }
                    g.snapshot.phase = if g.api.is_some() { "ready" } else { "disconnected" }.into();
                    g.emit();
                });

                let snap = self.snapshot().await;
                json!({ "ok": true, "state": snap })
            }
            "stop" => {
                let stop_tx = {
                    let mut g = self.inner.lock().await;
                    if g.snapshot.phase != "streaming" {
                        return json!({ "ok": false, "error": "No streaming session to stop.", "state": g.snapshot });
                    }
                    g.snapshot.phase = "finishing".into();
                    g.emit();
                    g.active.as_mut().and_then(|a| a.stop_tx.take())
                };
                if let Some(tx) = stop_tx {
                    let _ = tx.send(()).await;
                }
                let snap = self.snapshot().await;
                json!({ "ok": true, "state": snap })
            }
            "cancel" => {
                let cancel_tx = {
                    let mut g = self.inner.lock().await;
                    g.active.as_mut().and_then(|a| a.cancel_tx.take())
                };
                if let Some(tx) = cancel_tx {
                    let _ = tx.send(());
                }
                let snap = self.snapshot().await;
                json!({ "ok": true, "state": snap })
            }
            _ => json!({ "ok": false, "error": format!("unknown cmd '{op}'") }),
        }
    }
}

enum SessionEnd {
    Cancelled,
    Failed(String),
}

enum HelperEvent {
    Audio(Vec<u8>),
    StartOk,
    Eof,
    Error(String),
}

fn find_helper_binary(explicit: Option<PathBuf>) -> Option<PathBuf> {
    if let Some(p) = explicit {
        if p.exists() {
            return Some(p);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for candidate in ["luna-audio-helper.exe", "luna-audio-helper"] {
                let sibling = dir.join(candidate);
                if sibling.exists() {
                    return Some(sibling);
                }
            }
        }
    }
    None
}

#[cfg(windows)]
async fn spawn_helper_pair(
    helper_bin: PathBuf,
    fake_audio: bool,
    input_wav: Option<String>,
    job: Option<Arc<KillOnCloseJob>>,
) -> Result<(tokio::net::windows::named_pipe::NamedPipeServer, tokio::process::Child), String> {
    let seq = HELPER_SEQ.fetch_add(1, Ordering::Relaxed);
    let pipe_name = format!(r"\\.\pipe\luna-audio-helper-{}-{seq}", std::process::id());
    let server = crate::win_sec::create_owner_only_pipe(&pipe_name, true, Some(1))?;

    let mut cmd = tokio::process::Command::new(helper_bin);
    cmd.arg("--pipe").arg(&pipe_name);
    if fake_audio {
        cmd.arg("--fake");
    }
    if let Some(wav) = input_wav {
        cmd.arg("--input-wav").arg(wav);
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .kill_on_drop(true);
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);

    let mut child = cmd.spawn().map_err(|e| format!("spawn luna-audio-helper: {e}"))?;
    if let Some(ref j) = job {
        if let Some(raw) = child.raw_handle() {
            if let Err(e) = j.assign_raw_handle(raw) {
                eprintln!("[luna-community-daemon] warning: Job assignment failed: {e}");
            }
        }
    }

    match tokio::time::timeout(Duration::from_secs(5), server.connect()).await {
        Ok(Ok(())) => Ok((server, child)),
        Ok(Err(e)) => {
            let _ = child.kill().await;
            let _ = child.wait().await;
            Err(format!("accept helper pipe: {e}"))
        }
        Err(_) => {
            let _ = child.kill().await;
            let _ = child.wait().await;
            Err("timed out waiting for luna-audio-helper pipe connection".to_string())
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn run_session(
    state: DaemonState,
    api: CommunityApi,
    token: Zeroizing<String>,
    provider: String,
    source: String,
    target: String,
    audio_source: String,
    input_wav: Option<String>,
    sample: bool,
    initial_muted: bool,
    fake_audio: bool,
    helper_path: Option<PathBuf>,
    job: Option<Arc<KillOnCloseJob>>,
    mut stop_rx: mpsc::Receiver<()>,
    mut cancel_rx: tokio::sync::oneshot::Receiver<()>,
    mut mute_rx: mpsc::UnboundedReceiver<bool>,
) -> Result<(), SessionEnd> {
    // Allow immediate cancellation throughout setup (`prepare`, WebSocket handshake, `session_started`).
    let ticket = tokio::select! {
        _ = &mut cancel_rx => return Err(SessionEnd::Cancelled),
        r = tokio::time::timeout(Duration::from_secs(15), api.prepare(&provider, &token)) => {
            match r {
                Ok(Ok(t)) => t,
                Ok(Err(e)) => return Err(SessionEnd::Failed(e.to_string())),
                Err(_) => return Err(SessionEnd::Failed("Session prepare timed out".into())),
            }
        }
    };
    let mut ws = tokio::select! {
        _ = &mut cancel_rx => return Err(SessionEnd::Cancelled),
        r = tokio::time::timeout(Duration::from_secs(15), api.stream()) => {
            match r {
                Ok(Ok(s)) => s,
                Ok(Err(e)) => return Err(SessionEnd::Failed(e.to_string())),
                Err(_) => return Err(SessionEnd::Failed("WebSocket connect timed out".into())),
            }
        }
    };

    let start_frame = StartFrame::new(
        ticket.session_id,
        ticket.ticket,
        provider,
        source,
        vec![target],
    );
    tokio::select! {
        _ = &mut cancel_rx => return Err(SessionEnd::Cancelled),
        r = tokio::time::timeout(Duration::from_secs(10), CommunityApi::send_json(&mut ws, &start_frame)) => {
            match r {
                Ok(Ok(())) => {}
                Ok(Err(e)) => return Err(SessionEnd::Failed(e.to_string())),
                Err(_) => return Err(SessionEnd::Failed("Sending start frame timed out".into())),
            }
        }
    };
    let first = tokio::select! {
        _ = &mut cancel_rx => return Err(SessionEnd::Cancelled),
        r = tokio::time::timeout(Duration::from_secs(15), CommunityApi::next_event(&mut ws)) => {
            match r {
                Ok(Ok(ev)) => ev,
                Ok(Err(e)) => return Err(SessionEnd::Failed(e.to_string())),
                Err(_) => return Err(SessionEnd::Failed("Waiting for session_started timed out".into())),
            }
        }
    };
    if first.event_type == "error" {
        return Err(SessionEnd::Failed(
            first.error.unwrap_or_else(|| "Session start failed".into()),
        ));
    }
    if first.event_type != "session_started" {
        return Err(SessionEnd::Failed(CommunityError::InvalidResponse.to_string()));
    }

    let helper_bin = if !sample {
        let Some(bin) = find_helper_binary(helper_path) else {
            return Err(SessionEnd::Failed("luna-audio-helper.exe not found; cannot start live capture".into()));
        };
        Some(bin)
    } else {
        None
    };

    #[cfg(windows)]
    let (mut helper_tx, mut helper_evt_rx, mut helper_guard) = if let Some(bin) = helper_bin {
        let (stream, child) = tokio::select! {
            _ = &mut cancel_rx => return Err(SessionEnd::Cancelled),
            r = spawn_helper_pair(bin, fake_audio, input_wav.clone(), job) => r.map_err(SessionEnd::Failed)?,
        };
        let (mut h_read, mut h_write) = tokio::io::split(stream);
        let (htx, mut hrx) = mpsc::unbounded_channel::<Vec<u8>>();
        let (etx, mut erx) = mpsc::channel::<HelperEvent>(256);

        tokio::spawn(async move {
            while let Some(bytes) = hrx.recv().await {
                if h_write.write_all(&bytes).await.is_err() {
                    break;
                }
            }
        });
        tokio::spawn(async move {
            let mut decoder = IPCFrameDecoder::new();
            let mut buf = vec![0u8; 32 * 1024];
            let mut ws_chunker = luna_win_core::FrameChunker::new(COMMUNITY_WS_CHUNK_BYTES);
            loop {
                match h_read.read(&mut buf).await {
                    Ok(0) => {
                        let _ = etx.send(HelperEvent::Error("audio helper exited unexpectedly".into())).await;
                        break;
                    }
                    Err(e) => {
                        let _ = etx.send(HelperEvent::Error(format!("audio helper pipe error: {e}"))).await;
                        break;
                    }
                    Ok(n) => {
                        let msgs = match decoder.feed(&buf[..n]) {
                            Ok(m) => m,
                            Err(e) => {
                                let _ = etx.send(HelperEvent::Error(format!("audio helper bad IPC frame: {e}"))).await;
                                break;
                            }
                        };
                        for msg in msgs {
                            if msg.msg_type == IPCMessageType::Audio as u8 && msg.payload.len() > 1 {
                                let _origin = AudioOrigin::from_u8(msg.payload[0]);
                                for chunk in ws_chunker.append(&msg.payload[1..]) {
                                    let _ = etx.send(HelperEvent::Audio(chunk)).await;
                                }
                            } else if msg.msg_type == IPCMessageType::Control as u8 {
                                if let Ok(ev) = serde_json::from_slice::<Value>(&msg.payload) {
                                    if ev.get("id").and_then(Value::as_u64) == Some(2) {
                                        if ev.get("ok").and_then(Value::as_bool) == Some(true) {
                                            let _ = etx.send(HelperEvent::StartOk).await;
                                        } else {
                                            let msg = ev
                                                .get("error")
                                                .and_then(Value::as_str)
                                                .unwrap_or("audio capture start failed")
                                                .to_string();
                                            let _ = etx.send(HelperEvent::Error(msg)).await;
                                            return;
                                        }
                                        continue;
                                    }
                                    let name = ev.get("event").and_then(Value::as_str);
                                    let capture_lost = ev.get("captureLost").and_then(Value::as_bool) == Some(true);
                                    if name == Some("error") && capture_lost {
                                        let msg = ev
                                            .get("message")
                                            .and_then(Value::as_str)
                                            .unwrap_or("audio capture failed")
                                            .to_string();
                                        let _ = etx.send(HelperEvent::Error(msg)).await;
                                        return;
                                    }
                                    if name == Some("stopped") {
                                        if let Some(tail) = ws_chunker.flush(true) {
                                            let _ = etx.send(HelperEvent::Audio(tail)).await;
                                        }
                                        let _ = etx.send(HelperEvent::Eof).await;
                                        return;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        if let Ok(f) = IPCCodec::encode_control(&json!({ "cmd": "setVolume", "volume": if initial_muted { 0.0 } else { 1.0 }, "id": 1 })) {
            let _ = htx.send(f);
        }
        let wire_source = if audio_source == "systemAudio" { "system" } else { "mic" };
        if let Ok(f) = IPCCodec::encode_control(&json!({ "cmd": "start", "source": wire_source, "id": 2 })) {
            let _ = htx.send(f);
        }

        // Wait for explicit positive `start` ack BEFORE transitioning to `streaming`!
        let start_res = tokio::select! {
            _ = &mut cancel_rx => Err(SessionEnd::Cancelled),
            r = tokio::time::timeout(Duration::from_secs(6), async {
                loop {
                    match erx.recv().await {
                        Some(HelperEvent::StartOk) => return Ok(()),
                        Some(HelperEvent::Error(e)) => return Err(SessionEnd::Failed(e)),
                        Some(HelperEvent::Audio(_)) => continue,
                        Some(HelperEvent::Eof) => return Err(SessionEnd::Failed("audio helper stopped before start ack".into())),
                        None => return Err(SessionEnd::Failed("audio helper closed before start ack".into())),
                    }
                }
            }) => {
                match r {
                    Ok(inner) => inner,
                    Err(_) => Err(SessionEnd::Failed("timed out waiting for audio helper start ack".into())),
                }
            }
        };
        if let Err(end) = start_res {
            drop(htx);
            let mut c = child;
            let _ = c.kill().await;
            let _ = c.wait().await;
            return Err(end);
        }
        (Some(htx), Some(erx), Some(child))
    } else {
        (None, None, None)
    };

    #[cfg(not(windows))]
    let (mut helper_tx, mut helper_evt_rx, mut helper_guard): (
        Option<mpsc::UnboundedSender<Vec<u8>>>,
        Option<mpsc::Receiver<HelperEvent>>,
        Option<tokio::process::Child>,
    ) = {
        let _ = (helper_bin, fake_audio, input_wav, job, audio_source, initial_muted);
        (None, None, None)
    };

    {
        let mut g = state.inner.lock().await;
        g.snapshot.phase = "streaming".into();
        g.emit();
    }

    let (mut ws_write, mut ws_read) = ws.split();
    let mut captions = CaptionState::default();
    let mut last_rate: Option<u32> = None;
    let mut playback_ends_at = tokio::time::Instant::now();
    let mut finished = false;
    let mut sent_stop = false;
    let mut stopping_helper = false;
    let stop_drain_deadline = tokio::time::sleep(Duration::from_secs(3600));
    tokio::pin!(stop_drain_deadline);

    let mut sample_interval = tokio::time::interval(Duration::from_millis(100));
    let mut sample_sent = 0usize;
    let sample_silence = vec![0u8; COMMUNITY_WS_CHUNK_BYTES];

    let result = loop {
        tokio::select! {
            _ = &mut cancel_rx => {
                break Err(SessionEnd::Cancelled);
            }
            Some(muted) = mute_rx.recv() => {
                if finished && muted {
                    break Ok(());
                }
                if let Some(ref htx) = helper_tx {
                    if let Ok(f) = IPCCodec::encode_control(&json!({ "cmd": "setVolume", "volume": if muted { 0.0 } else { 1.0 } })) {
                        let _ = htx.send(f);
                    }
                }
            }
            Some(_) = stop_rx.recv(), if !sent_stop && !stopping_helper => {
                if let Some(ref htx) = helper_tx {
                    stopping_helper = true;
                    stop_drain_deadline.as_mut().reset(tokio::time::Instant::now() + Duration::from_millis(1500));
                    if let Ok(f) = IPCCodec::encode_control(&json!({ "cmd": "stop" })) {
                        let _ = htx.send(f);
                    }
                } else {
                    sent_stop = true;
                    if let Err(e) = ws_write.send(Message::Text(r#"{"type":"stop"}"#.into())).await {
                        break Err(SessionEnd::Failed(format!("failed to send WS stop: {e}")));
                    }
                }
            }
            _ = &mut stop_drain_deadline, if stopping_helper && !sent_stop => {
                stopping_helper = false;
                sent_stop = true;
                eprintln!("[luna-community-daemon] helper stop drain expired after 1500ms; sending WS stop");
                if let Err(e) = ws_write.send(Message::Text(r#"{"type":"stop"}"#.into())).await {
                    break Err(SessionEnd::Failed(format!("failed to send WS stop: {e}")));
                }
            }
            _ = sample_interval.tick(), if sample && !sent_stop => {
                if sample_sent < 12 {
                    if let Err(e) = ws_write.send(Message::Binary(sample_silence.clone().into())).await {
                        break Err(SessionEnd::Failed(e.to_string()));
                    }
                    sample_sent += 1;
                } else {
                    sent_stop = true;
                    {
                        let mut g = state.inner.lock().await;
                        if g.snapshot.phase == "streaming" {
                            g.snapshot.phase = "finishing".into();
                            g.emit();
                        }
                    }
                    if let Err(e) = ws_write.send(Message::Text(r#"{"type":"stop"}"#.into())).await {
                        break Err(SessionEnd::Failed(e.to_string()));
                    }
                }
            }
            maybe_evt = async {
                match helper_evt_rx.as_mut() {
                    Some(rx) => rx.recv().await,
                    None => std::future::pending().await,
                }
            }, if !sent_stop => {
                match maybe_evt {
                    Some(HelperEvent::StartOk) => {}
                    Some(HelperEvent::Audio(chunk)) => {
                        if let Err(e) = ws_write.send(Message::Binary(chunk.into())).await {
                            break Err(SessionEnd::Failed(e.to_string()));
                        }
                    }
                    Some(HelperEvent::Eof) => {
                        sent_stop = true;
                        stopping_helper = false;
                        {
                            let mut g = state.inner.lock().await;
                            if g.snapshot.phase == "streaming" {
                                g.snapshot.phase = "finishing".into();
                                g.emit();
                            }
                        }
                        if let Err(e) = ws_write.send(Message::Text(r#"{"type":"stop"}"#.into())).await {
                            break Err(SessionEnd::Failed(e.to_string()));
                        }
                    }
                    Some(HelperEvent::Error(e)) => {
                        break Err(SessionEnd::Failed(e));
                    }
                    None => {
                        break Err(SessionEnd::Failed("audio helper disconnected unexpectedly".into()));
                    }
                }
            }
            _ = async {
                // The helper exits once it has played all speech. Its length is the limit, in case the helper hangs.
                if let Some(child) = helper_guard.as_mut() {
                    let _ = tokio::time::timeout_at(playback_ends_at, child.wait()).await;
                }
            }, if finished => {
                break Ok(());
            }
            msg = ws_read.next(), if !finished => {
                let raw_text = match msg {
                    Some(Ok(Message::Text(t))) => t.to_string(),
                    Some(Ok(Message::Binary(b))) => String::from_utf8_lossy(&b).into_owned(),
                    Some(Ok(Message::Ping(_) | Message::Pong(_) | Message::Frame(_))) => continue,
                    Some(Ok(Message::Close(_))) | None => {
                        break Err(SessionEnd::Failed("WebSocket closed unexpectedly".into()));
                    }
                    Some(Err(e)) => break Err(SessionEnd::Failed(e.to_string())),
                };
                let event: luna_win_core::StreamEvent = match serde_json::from_str(&raw_text) {
                    Ok(ev) => ev,
                    Err(_) => break Err(SessionEnd::Failed(CommunityError::InvalidResponse.to_string())),
                };
                let effect = match captions.apply(&event) {
                    Ok(eff) => eff,
                    Err(e) => break Err(SessionEnd::Failed(e.to_string())),
                };
                {
                    let mut g = state.inner.lock().await;
                    g.snapshot.original = CaptionView::from(&captions.original);
                    g.snapshot.translation = CaptionView::from(&captions.translation);
                    g.snapshot.received_audio_chunks = captions.received_audio_chunks;
                    g.emit();
                }
                match effect {
                    CaptionStateEffect::None => {}
                    CaptionStateEffect::PlayAudio { pcm, sample_rate } => {
                        if let Some(ref htx) = helper_tx {
                            if last_rate != Some(sample_rate) {
                                last_rate = Some(sample_rate);
                                if let Ok(f) = IPCCodec::encode_control(&json!({ "cmd": "play", "sampleRate": sample_rate })) {
                                    let _ = htx.send(f);
                                }
                            }
                            if let Ok(f) = IPCCodec::encode_typed(IPCMessageType::Playback, &pcm) {
                                let _ = htx.send(f);
                            }
                            let length = Duration::from_secs_f64(pcm.len() as f64 / 2.0 / f64::from(sample_rate.max(1)));
                            playback_ends_at = playback_ends_at.max(tokio::time::Instant::now()) + length;
                        }
                    }
                    CaptionStateEffect::Finished => {
                        let _ = ws_write.close().await;
                        sent_stop = true;
                        // All speech was sent, but not heard yet. Once disconnected, the helper plays it and exits.
                        finished = true;
                        if let (Some(htx), Ok(f)) = (&helper_tx, IPCCodec::encode_control(&json!({ "cmd": "stop" }))) {
                            // If it still captures, the pipe only closes after its `stopped`.
                            let _ = htx.send(f);
                        }
                        helper_tx = None;
                        let mut g = state.inner.lock().await;
                        if g.snapshot.phase == "streaming" {
                            g.snapshot.phase = "finishing".into();
                            g.emit();
                        }
                        if g.snapshot.muted {
                            break Ok(());
                        }
                    }
                    CaptionStateEffect::Error(err) => {
                        break Err(SessionEnd::Failed(err));
                    }
                }
            }
        }
    };

    drop(helper_tx);
    if let Some(mut child) = helper_guard.take() {
        let _ = tokio::time::timeout(Duration::from_secs(2), child.wait()).await;
        let _ = child.kill().await;
        let _ = child.wait().await;
    }

    result
}

pub async fn run_server(pipe_name: String, state: DaemonState) -> Result<(), String> {
    let validated = luna_win_core::validate_pipe_name(&pipe_name)?;
    #[cfg(not(windows))]
    {
        let _ = (validated, state);
        return Err("Windows Named Pipe daemon server only runs on Windows".into());
    }
    #[cfg(windows)]
    {
        let mut server = crate::win_sec::create_owner_only_pipe(&validated, true, None)?;
        eprintln!("[luna-community-daemon] listening on {validated}");

        loop {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => break,
                res = server.connect() => {
                    if let Err(e) = res {
                        eprintln!("[luna-community-daemon] pipe accept error: {e}");
                        tokio::time::sleep(Duration::from_millis(50)).await;
                        continue;
                    }
                    let connected = server;
                    server = match crate::win_sec::create_owner_only_pipe(&validated, false, None) {
                        Ok(next) => next,
                        Err(e) => {
                            eprintln!("[luna-community-daemon] create next pipe instance failed: {e}");
                            return Err(e);
                        }
                    };
                    let st = state.clone();
                    tokio::spawn(async move {
                        handle_client(connected, st).await;
                    });
                }
            }
        }
        Ok(())
    }
}

#[cfg(windows)]
async fn read_bounded_line<R: AsyncBufReadExt + Unpin>(
    reader: &mut R,
    max_bytes: usize,
) -> std::io::Result<Option<String>> {
    let mut buf = Vec::new();
    loop {
        let available = reader.fill_buf().await?;
        if available.is_empty() {
            if buf.is_empty() {
                return Ok(None);
            }
            return Ok(Some(String::from_utf8_lossy(&buf).into_owned()));
        }
        if let Some(pos) = available.iter().position(|&b| b == b'\n') {
            if buf.len() + pos + 1 > max_bytes {
                buf.zeroize();
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "RPC line exceeds 1 MiB limit",
                ));
            }
            buf.extend_from_slice(&available[..=pos]);
            reader.consume(pos + 1);
            let s = String::from_utf8_lossy(&buf).into_owned();
            buf.zeroize();
            return Ok(Some(s));
        }
        if buf.len() + available.len() > max_bytes {
            buf.zeroize();
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "RPC line exceeds 1 MiB limit",
            ));
        }
        let len = available.len();
        buf.extend_from_slice(available);
        reader.consume(len);
    }
}

#[cfg(windows)]
async fn handle_client(
    stream: tokio::net::windows::named_pipe::NamedPipeServer,
    state: DaemonState,
) {
    let (reader, mut writer) = tokio::io::split(stream);
    let mut reader = BufReader::new(reader);

    while let Ok(Some(mut line)) = read_bounded_line(&mut reader, MAX_RPC_LINE_BYTES).await {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            line.zeroize();
            continue;
        }
        let parsed = serde_json::from_str::<Value>(trimmed);
        line.zeroize();
        let Ok(mut cmd) = parsed else {
            let _ = writer.write_all(b"{\"ok\":false,\"error\":\"invalid JSON\"}\n").await;
            continue;
        };
        if cmd.get("cmd").and_then(Value::as_str) == Some("subscribe") {
            let (initial, mut rx) = state.subscribe().await;
            let first = serde_json::to_string(&json!({ "event": "state", "state": initial })).unwrap_or_default();
            if writer.write_all(format!("{first}\n").as_bytes()).await.is_err() {
                return;
            }
            loop {
                match rx.recv().await {
                    Ok(snap) => {
                        let line = serde_json::to_string(&json!({ "event": "state", "state": snap })).unwrap_or_default();
                        if writer.write_all(format!("{line}\n").as_bytes()).await.is_err() {
                            return;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => return,
                }
            }
        }
        let reply = state.handle_command(&cmd).await;
        if let Some(map) = cmd.as_object_mut() {
            if let Some(Value::String(pw)) = map.get_mut("password") {
                pw.zeroize();
            }
        }
        let out = serde_json::to_string(&reply).unwrap_or_else(|_| "{\"ok\":false}".into());
        if writer.write_all(format!("{out}\n").as_bytes()).await.is_err() {
            return;
        }
    }
}
