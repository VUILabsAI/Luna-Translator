use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use luna_linux_core::{
    AudioOrigin, CaptionState, CaptionStateEffect, CommunityApi, CommunityError, IPCCodec,
    IPCFrameDecoder, IPCMessageType, StartFrame, WorkspaceConfig, COMMUNITY_WS_CHUNK_BYTES,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{broadcast, mpsc, Mutex};
use tokio_tungstenite::tungstenite::Message;
use zeroize::{Zeroize, Zeroizing};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CaptionView {
    pub text: String,
    pub confirmed: String,
    pub draft: String,
}

impl From<&luna_linux_core::LiveCaption> for CaptionView {
    fn from(c: &luna_linux_core::LiveCaption) -> Self {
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
    fake_audio: bool,
    helper_path: Option<PathBuf>,
    events_tx: broadcast::Sender<WorkspaceSnapshot>,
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
        Self {
            inner: Arc::new(Mutex::new(DaemonInner {
                snapshot: WorkspaceSnapshot::default(),
                api: None,
                token: None,
                active: None,
                fake_audio,
                helper_path,
                events_tx,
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

                // P0-1: Validate URL BEFORE storing in snapshot or broadcasting to subscribers.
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

                {
                    let mut g = self.inner.lock().await;
                    if g.snapshot.phase != "disconnected" {
                        drop(password);
                        return json!({ "ok": false, "error": "Already connected or connecting." });
                    }
                    g.snapshot.address = sanitized_address;
                    g.snapshot.phase = "connecting".into();
                    g.snapshot.error = None;
                    g.emit();
                }

                let res = api.connect(&password).await;
                // Deterministic zeroize wipe immediately after exchanging for accessToken.
                drop(password);

                match res {
                    Ok((config, token)) => {
                        let mut g = self.inner.lock().await;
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
                        g.snapshot.phase = "disconnected".into();
                        g.snapshot.error = Some(e.to_string());
                        g.emit();
                        json!({ "ok": false, "error": e.to_string(), "state": g.snapshot })
                    }
                }
            }
            "disconnect" => {
                let mut g = self.inner.lock().await;
                if g.busy() {
                    return json!({ "ok": false, "error": "Stop the active session before disconnecting." });
                }
                g.api = None;
                g.token = None;
                g.snapshot.config = None;
                g.snapshot.provider.clear();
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
                    }
                }
                if !g.busy() {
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
                    if let Some(audio_src) = cmd.get("audioSource").and_then(Value::as_str) {
                        if matches!(audio_src, "mic" | "microphone") {
                            g.snapshot.audio_source = "microphone".into();
                        } else if matches!(audio_src, "system" | "systemAudio") {
                            g.snapshot.audio_source = "systemAudio".into();
                        }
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
                let (api, token, provider, source, target, audio_source, input_wav, muted, fake_audio, helper_path) = {
                    let mut g = self.inner.lock().await;
                    if g.snapshot.phase != "ready" {
                        return json!({ "ok": false, "error": "Workspace is not ready." });
                    }
                    if sample && g.snapshot.provider != "demo" {
                        return json!({ "ok": false, "error": "Sample run requires the demo provider." });
                    }
                    if g.snapshot.provider.is_empty() || g.snapshot.source == g.snapshot.target {
                        return json!({ "ok": false, "error": "Select a provider and two distinct languages." });
                    }
                    let (Some(api), Some(token)) = (g.api.clone(), g.token.clone()) else {
                        return json!({ "ok": false, "error": "Not connected." });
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

fn find_helper_binary(explicit: Option<PathBuf>) -> Option<PathBuf> {
    if let Some(p) = explicit {
        if p.exists() {
            return Some(p);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let sibling = dir.join("luna-audio-helper");
            if sibling.exists() {
                return Some(sibling);
            }
        }
    }
    None
}

async fn spawn_helper_pair(
    helper_bin: PathBuf,
    fake_audio: bool,
    input_wav: Option<String>,
) -> Result<(UnixStream, tokio::process::Child, PathBuf), String> {
    let sock_path = std::env::temp_dir().join(format!(
        "luna-audio-helper-{}-{}.sock",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let _ = std::fs::remove_file(&sock_path);
    let listener = UnixListener::bind(&sock_path).map_err(|e| format!("bind helper socket: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&sock_path, std::fs::Permissions::from_mode(0o600));
    }

    let mut cmd = tokio::process::Command::new(helper_bin);
    cmd.arg("--socket").arg(&sock_path);
    if fake_audio {
        cmd.arg("--fake");
    }
    if let Some(wav) = input_wav {
        cmd.arg("--input-wav").arg(wav);
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit());
    let child = cmd.spawn().map_err(|e| format!("spawn luna-audio-helper: {e}"))?;

    let (stream, _) = tokio::time::timeout(Duration::from_secs(5), listener.accept())
        .await
        .map_err(|_| "timed out waiting for luna-audio-helper connection".to_string())?
        .map_err(|e| format!("accept helper socket: {e}"))?;
    drop(listener);
    Ok((stream, child, sock_path))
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
    mut stop_rx: mpsc::Receiver<()>,
    mut cancel_rx: tokio::sync::oneshot::Receiver<()>,
    mut mute_rx: mpsc::UnboundedReceiver<bool>,
) -> Result<(), SessionEnd> {
    let ticket = api
        .prepare(&provider, &token)
        .await
        .map_err(|e| SessionEnd::Failed(e.to_string()))?;
    let mut ws = api
        .stream()
        .await
        .map_err(|e| SessionEnd::Failed(e.to_string()))?;

    let start_frame = StartFrame::new(
        ticket.session_id,
        ticket.ticket,
        provider,
        source,
        vec![target],
    );
    CommunityApi::send_json(&mut ws, &start_frame)
        .await
        .map_err(|e| SessionEnd::Failed(e.to_string()))?;
    let first = CommunityApi::next_event(&mut ws)
        .await
        .map_err(|e| SessionEnd::Failed(e.to_string()))?;
    if first.event_type == "error" {
        return Err(SessionEnd::Failed(
            first.error.unwrap_or_else(|| "Session start failed".into()),
        ));
    }
    if first.event_type != "session_started" {
        return Err(SessionEnd::Failed(CommunityError::InvalidResponse.to_string()));
    }

    // Spawn luna-audio-helper when available for live mic/system capture and TTS playback.
    let helper_bin = if !sample {
        find_helper_binary(helper_path)
    } else {
        None
    };

    let (mut helper_tx, mut helper_audio_rx, mut helper_err_rx, mut helper_guard) = if let Some(bin) = helper_bin {
        let (stream, child, sock_path) = spawn_helper_pair(bin, fake_audio, input_wav.clone())
            .await
            .map_err(SessionEnd::Failed)?;
        let (mut h_read, mut h_write) = stream.into_split();
        let (htx, mut hrx) = mpsc::unbounded_channel::<Vec<u8>>();
        let (atx, arx) = mpsc::unbounded_channel::<Vec<u8>>();
        let (err_tx, err_rx) = tokio::sync::oneshot::channel::<String>();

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
            let mut ws_chunker = luna_linux_core::FrameChunker::new(COMMUNITY_WS_CHUNK_BYTES);
            let mut eof_reached = false;
            let mut err_tx = Some(err_tx);
            loop {
                match h_read.read(&mut buf).await {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        let Ok(msgs) = decoder.feed(&buf[..n]) else { break };
                        for msg in msgs {
                            if msg.msg_type == IPCMessageType::Audio as u8 && msg.payload.len() > 1 {
                                let _origin = AudioOrigin::from_u8(msg.payload[0]);
                                for chunk in ws_chunker.append(&msg.payload[1..]) {
                                    let _ = atx.send(chunk);
                                }
                            } else if msg.msg_type == IPCMessageType::Control as u8 {
                                if let Ok(ev) = serde_json::from_slice::<Value>(&msg.payload) {
                                    // Surface helper `start` command rejection (id == 2, ok == false) immediately.
                                    if ev.get("id").and_then(Value::as_u64) == Some(2)
                                        && ev.get("ok").and_then(Value::as_bool) == Some(false)
                                    {
                                        let msg = ev
                                            .get("error")
                                            .and_then(Value::as_str)
                                            .unwrap_or("audio capture start failed")
                                            .to_string();
                                        if let Some(tx) = err_tx.take() {
                                            let _ = tx.send(msg);
                                        }
                                        return;
                                    }
                                    let name = ev.get("event").and_then(Value::as_str);
                                    let capture_lost = ev.get("captureLost").and_then(Value::as_bool) == Some(true);
                                    if name == Some("error") && capture_lost {
                                        let msg = ev
                                            .get("message")
                                            .and_then(Value::as_str)
                                            .unwrap_or("audio capture failed")
                                            .to_string();
                                        if let Some(tx) = err_tx.take() {
                                            let _ = tx.send(msg);
                                        }
                                        return;
                                    }
                                    if name == Some("stopped") {
                                        eof_reached = true;
                                        break;
                                    }
                                }
                            }
                        }
                        if eof_reached {
                            break;
                        }
                    }
                }
            }
            if let Some(tail) = ws_chunker.flush(true) {
                let _ = atx.send(tail);
            }
        });

        // Initial mute & start capture command.
        if let Ok(f) = IPCCodec::encode_control(&json!({ "cmd": "setVolume", "volume": if initial_muted { 0.0 } else { 1.0 }, "id": 1 })) {
            let _ = htx.send(f);
        }
        let wire_source = if audio_source == "systemAudio" { "system" } else { "mic" };
        if let Ok(f) = IPCCodec::encode_control(&json!({ "cmd": "start", "source": wire_source, "id": 2 })) {
            let _ = htx.send(f);
        }
        (Some(htx), Some(arx), Some(err_rx), Some((child, sock_path)))
    } else {
        (None, None, None, None)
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
            helper_err = async {
                match helper_err_rx.as_mut() {
                    Some(rx) => rx.await.ok(),
                    None => std::future::pending().await,
                }
            } => {
                if let Some(msg) = helper_err {
                    break Err(SessionEnd::Failed(msg));
                }
                helper_err_rx = None;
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
                    // Ask helper to stop and flush its padded tail BEFORE sending WS stop.
                    stopping_helper = true;
                    stop_drain_deadline.as_mut().reset(tokio::time::Instant::now() + Duration::from_millis(1500));
                    if let Ok(f) = IPCCodec::encode_control(&json!({ "cmd": "stop" })) {
                        let _ = htx.send(f);
                    }
                } else {
                    sent_stop = true;
                    let _ = ws_write.send(Message::Text(r#"{"type":"stop"}"#.into())).await;
                }
            }
            _ = &mut stop_drain_deadline, if stopping_helper && !sent_stop => {
                stopping_helper = false;
                sent_stop = true;
                let _ = ws_write.send(Message::Text(r#"{"type":"stop"}"#.into())).await;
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
            maybe_chunk = async {
                match helper_audio_rx.as_mut() {
                    Some(rx) => rx.recv().await,
                    None => std::future::pending().await,
                }
            }, if !sent_stop => {
                match maybe_chunk {
                    Some(chunk) => {
                        if let Err(e) = ws_write.send(Message::Binary(chunk.into())).await {
                            break Err(SessionEnd::Failed(e.to_string()));
                        }
                    }
                    None => {
                        // Helper EOF (e.g. finished --input-wav) -> send stop frame.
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
            }
            _ = async {
                // The helper exits once it has played all speech. Its length is the limit, in case the helper hangs.
                if let Some((child, _)) = helper_guard.as_mut() {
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
                let event: luna_linux_core::StreamEvent = match serde_json::from_str(&raw_text) {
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
    if let Some((mut child, sock_path)) = helper_guard.take() {
        let _ = tokio::time::timeout(Duration::from_secs(2), child.wait()).await;
        let _ = child.kill().await;
        let _ = std::fs::remove_file(&sock_path);
    }

    result
}

pub async fn run_server(socket_path: PathBuf, state: DaemonState) -> Result<(), String> {
    if let Some(parent) = socket_path.parent() {
        let existed = parent.exists();
        if !existed {
            std::fs::create_dir_all(parent).map_err(|e| format!("create socket dir: {e}"))?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700));
            }
        }
    }
    // P0-4: Refuse to clobber non-socket files or active listening Unix sockets.
    if let Ok(meta) = std::fs::symlink_metadata(&socket_path) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileTypeExt;
            if !meta.file_type().is_socket() {
                return Err(format!(
                    "refusing to overwrite non-socket file at {}",
                    socket_path.display()
                ));
            }
        }
        match std::os::unix::net::UnixStream::connect(&socket_path) {
            Ok(_) => {
                return Err(format!(
                    "another daemon is already listening on {}",
                    socket_path.display()
                ));
            }
            Err(e) if matches!(e.kind(), std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::NotFound) => {
                std::fs::remove_file(&socket_path)
                    .map_err(|rm_err| format!("remove stale socket {}: {rm_err}", socket_path.display()))?;
            }
            Err(e) => {
                return Err(format!(
                    "refusing to remove existing socket {}: {e}",
                    socket_path.display()
                ));
            }
        }
    }
    let listener = UnixListener::bind(&socket_path)
        .map_err(|e| format!("bind daemon socket {}: {e}", socket_path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&socket_path, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("chmod daemon socket: {e}"))?;
    }

    eprintln!("[luna-community-daemon] listening on {}", socket_path.display());

    let shutdown = async {
        #[cfg(unix)]
        {
            use tokio::signal::unix::{signal, SignalKind};
            let mut sigterm = signal(SignalKind::terminate()).ok();
            let mut sigint = signal(SignalKind::interrupt()).ok();
            tokio::select! {
                _ = async {
                    if let Some(ref mut s) = sigterm { s.recv().await; } else { std::future::pending::<()>().await; }
                } => {},
                _ = async {
                    if let Some(ref mut s) = sigint { s.recv().await; } else { std::future::pending::<()>().await; }
                } => {},
            }
        }
    };
    tokio::pin!(shutdown);

    loop {
        tokio::select! {
            _ = &mut shutdown => break,
            accepted = listener.accept() => {
                let (stream, _) = match accepted {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                let st = state.clone();
                tokio::spawn(async move {
                    handle_client(stream, st).await;
                });
            }
        }
    }

    let _ = std::fs::remove_file(&socket_path);
    Ok(())
}

async fn handle_client(stream: UnixStream, state: DaemonState) {
    let (reader, mut writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();

    while let Ok(Some(mut line)) = lines.next_line().await {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            line.zeroize();
            continue;
        }
        let parsed = serde_json::from_str::<Value>(trimmed);
        // Zeroize raw JSON line immediately so password bytes do not linger in the read buffer.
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

#[cfg(test)]
mod tests {
    use super::*;
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    use std::os::unix::fs::PermissionsExt;
    use tokio::net::TcpListener;

    /// Stands in for luna-audio-helper: once the socket closes, it plays the rest in real time and exits.
    const HELPER: &str = r#"#!/usr/bin/env python3
import socket, sys, time
daemon = socket.socket(socket.AF_UNIX)
daemon.connect(sys.argv[2])
ends_at = 0
while data := daemon.recv(65536):
    ends_at = max(ends_at, time.time()) + len(data) / 32000
daemon.sendall(b"\0\0\x19\x01\x02" + bytes(6401))  # the last audio from the microphone
if sys.argv[0].endswith("no-output-device"):
    sys.exit()
if sys.argv[0].endswith("helper-hangs"):
    time.sleep(60)
time.sleep(max(0, ends_at - time.time()))
open(sys.argv[0] + ".played", "w").close()
"#;

    /// Serves one session: 3 seconds of silence, then `seconds` of speech sent at once, and `end`.
    async fn serve_session(listener: TcpListener, seconds: usize, end: Value) {
        let (mut http, _) = listener.accept().await.unwrap();
        let _ = http.read(&mut [0u8; 4096]).await.unwrap();
        let ticket = r#"{"sessionId":"s","provider":"demo","ticket":"t","eventSchemaVersion":1}"#;
        let head = format!("HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n", ticket.len());
        http.write_all((head + ticket).as_bytes()).await.unwrap();
        let _ = http.read_to_end(&mut Vec::new()).await;

        let (tcp, _) = listener.accept().await.unwrap();
        let mut ws = tokio_tungstenite::accept_async(tcp).await.unwrap();
        let started = json!({ "type": "session_started" });
        ws.send(Message::Text(started.to_string().into())).await.unwrap();
        tokio::time::sleep(Duration::from_secs(3)).await;
        let mut events = vec![json!({ "type": "audio_config", "sampleRate": 16000 })];
        events.extend(vec![json!({ "type": "audio", "audio": STANDARD.encode([0u8; 32_000]) }); seconds]);
        events.push(end);
        for event in events {
            ws.send(Message::Text(event.to_string().into())).await.unwrap();
        }
        while let Some(Ok(_)) = ws.next().await {}
    }

    /// Runs one session, sending `command` once it is finishing. Returns whether all speech was played.
    async fn speech_is_played(helper: PathBuf, seconds: usize, end: Value, muted: bool, mut command: Option<Value>) -> bool {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(serve_session(listener, seconds, end));

        let state = DaemonState::new(true, Some(helper.clone()));
        {
            let mut g = state.inner.lock().await;
            g.api = Some(CommunityApi::new(&address).unwrap());
            g.token = Some(Zeroizing::new("token".into()));
            g.snapshot.provider = "demo".into();
            g.snapshot.phase = "ready".into();
            g.snapshot.muted = muted;
        }
        let (_, mut events) = state.subscribe().await;
        state.handle_command(&json!({ "cmd": "start" })).await;
        loop {
            match events.recv().await.unwrap().phase.as_str() {
                "finishing" => {
                    if let Some(command) = command.take() {
                        state.handle_command(&command).await;
                    }
                }
                "ready" => return helper.with_extension("played").exists(),
                _ => {}
            }
        }
    }

    #[tokio::test]
    async fn queued_speech_is_played_after_the_session_finishes() {
        let dir = std::env::temp_dir().join(format!("luna-daemon-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let finished = json!({ "type": "state", "state": "finished" });
        let failed = json!({ "type": "error", "error": "failed" });
        // Only the first session waits for its speech. The others must end long before 30 seconds.
        let cases = [
            ("finished", 4, &finished, false, None),
            ("failed", 30, &failed, false, None),
            ("muted", 30, &finished, true, None),
            ("muted-while-finishing", 30, &finished, false, Some(json!({ "cmd": "mute", "muted": true }))),
            ("cancelled-while-finishing", 30, &finished, false, Some(json!({ "cmd": "cancel" }))),
            ("no-output-device", 30, &finished, false, None),
            ("helper-hangs", 1, &finished, false, None),
        ];
        for (name, ..) in &cases {
            std::fs::write(dir.join(name), HELPER).unwrap();
            std::fs::set_permissions(dir.join(name), std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        let sessions = cases.map(|(name, seconds, end, muted, command)| {
            let session = speech_is_played(dir.join(name), seconds, end.clone(), muted, command);
            async move { (name, tokio::time::timeout(Duration::from_secs(20), session).await) }
        });
        let results = futures_util::future::join_all(sessions).await;
        std::fs::remove_dir_all(&dir).unwrap();
        for (name, played) in results {
            assert_eq!(played, Ok(name == "finished"), "session: {name}");
        }
    }
}
