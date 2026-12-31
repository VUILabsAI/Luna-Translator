use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CaptionView {
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub confirmed: String,
    #[serde(default)]
    pub draft: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ProviderView {
    pub id: String,
    pub ready: bool,
    #[serde(default)]
    pub source_languages: Option<Vec<String>>,
    #[serde(default)]
    pub target_languages: Option<Vec<String>>,
}

impl ProviderView {
    pub fn label(&self) -> &str {
        match self.id.as_str() {
            "demo" => "Simulation",
            "luna" => "Luna",
            "openai" => "OpenAI Realtime",
            "gemini" => "Gemini Live",
            "aliyun" => "Qwen LiveTranslate",
            other => other,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ConfigView {
    #[serde(default)]
    pub default_provider: String,
    #[serde(default)]
    pub providers: Vec<ProviderView>,
    #[serde(default)]
    pub consumer_source_languages: Vec<String>,
    #[serde(default)]
    pub consumer_target_languages: Vec<String>,
}

impl ConfigView {
    pub fn ready_providers(&self) -> Vec<&ProviderView> {
        self.providers.iter().filter(|p| p.ready).collect()
    }

    pub fn source_languages(&self, provider_id: &str) -> &[String] {
        self.providers
            .iter()
            .find(|p| p.id == provider_id)
            .and_then(|p| p.source_languages.as_deref())
            .filter(|l| !l.is_empty())
            .unwrap_or(&self.consumer_source_languages)
    }

    pub fn target_languages(&self, provider_id: &str) -> &[String] {
        self.providers
            .iter()
            .find(|p| p.id == provider_id)
            .and_then(|p| p.target_languages.as_deref())
            .filter(|l| !l.is_empty())
            .unwrap_or(&self.consumer_target_languages)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceSnapshot {
    #[serde(default = "default_phase")]
    pub phase: String,
    #[serde(default = "default_addr")]
    pub address: String,
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub audio_source: String,
    #[serde(default)]
    pub subtitle_display: String,
    #[serde(default)]
    pub input_wav: Option<String>,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub running_sample: bool,
    #[serde(default)]
    pub finished: bool,
    #[serde(default)]
    pub received_audio_chunks: usize,
    #[serde(default)]
    pub original: CaptionView,
    #[serde(default)]
    pub translation: CaptionView,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub config: Option<ConfigView>,
}

fn default_phase() -> String {
    "disconnected".into()
}

fn default_addr() -> String {
    "http://localhost:8088".into()
}

impl Default for WorkspaceSnapshot {
    fn default() -> Self {
        Self {
            phase: default_phase(),
            address: default_addr(),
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
            original: CaptionView::default(),
            translation: CaptionView::default(),
            error: None,
            config: None,
        }
    }
}

impl WorkspaceSnapshot {
    pub fn busy(&self) -> bool {
        matches!(self.phase.as_str(), "starting" | "streaming" | "finishing")
    }
}

pub fn default_socket_path() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_RUNTIME_DIR") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg).join("luna-translator").join("daemon.sock");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home)
            .join(".local")
            .join("state")
            .join("luna-translator")
            .join("daemon.sock");
    }
    std::env::temp_dir().join("luna-translator-daemon.sock")
}

fn find_daemon_binary() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let sibling = dir.join("luna-community-daemon");
            if sibling.exists() {
                return Some(sibling);
            }
        }
    }
    if let Ok(out) = Command::new("which").arg("luna-community-daemon").output() {
        if out.status.success() {
            let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !p.is_empty() {
                return Some(PathBuf::from(p));
            }
        }
    }
    None
}

/// Ensures `luna-community-daemon` is reachable at `socket`. If not running yet,
/// spawns a local sibling/PATH `luna-community-daemon serve` process.
pub fn ensure_daemon_running(socket: &Path) -> Result<Option<std::process::Child>, String> {
    if std::os::unix::net::UnixStream::connect(socket).is_ok() {
        return Ok(None);
    }
    let bin = find_daemon_binary()
        .ok_or_else(|| "luna-community-daemon not found next to executable or in PATH".to_string())?;
    let mut cmd = Command::new(bin);
    cmd.arg("--socket").arg(socket).arg("serve");
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit());
    let child = cmd.spawn().map_err(|e| format!("failed to spawn daemon: {e}"))?;

    let deadline = Instant::now() + Duration::from_secs(4);
    while Instant::now() < deadline {
        if std::os::unix::net::UnixStream::connect(socket).is_ok() {
            return Ok(Some(child));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Err("timed out waiting for luna-community-daemon socket".into())
}

pub enum DaemonUiEvent {
    Snapshot(WorkspaceSnapshot),
    Error(String),
}

/// Runs a dedicated tokio thread for subscribing to daemon state pushes and sending RPCs.
/// Uses `tokio::sync::mpsc` so command waiting never blocks the subscription task.
pub fn start_daemon_bridge(
    socket: PathBuf,
    ui_tx: mpsc::Sender<DaemonUiEvent>,
) -> tokio::sync::mpsc::UnboundedSender<Value> {
    let (cmd_tx, mut cmd_rx) = tokio::sync::mpsc::unbounded_channel::<Value>();
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");
        rt.block_on(async move {
            let sock_sub = socket.clone();
            let ui_sub = ui_tx.clone();
            tokio::spawn(async move {
                loop {
                    match UnixStream::connect(&sock_sub).await {
                        Ok(mut stream) => {
                            if stream.write_all(b"{\"cmd\":\"subscribe\"}\n").await.is_err() {
                                tokio::time::sleep(Duration::from_millis(300)).await;
                                continue;
                            }
                            let mut lines = BufReader::new(stream).lines();
                            while let Ok(Some(line)) = lines.next_line().await {
                                if let Ok(v) = serde_json::from_str::<Value>(&line) {
                                    if let Some(st) = v.get("state") {
                                        if let Ok(snap) = serde_json::from_value::<WorkspaceSnapshot>(st.clone()) {
                                            let _ = ui_sub.send(DaemonUiEvent::Snapshot(snap));
                                        }
                                    }
                                }
                            }
                        }
                        Err(_) => {
                            tokio::time::sleep(Duration::from_millis(300)).await;
                        }
                    }
                }
            });

            while let Some(payload) = cmd_rx.recv().await {
                match UnixStream::connect(&socket).await {
                    Ok(mut stream) => {
                        let line = serde_json::to_string(&payload).unwrap_or_default();
                        if stream.write_all(format!("{line}\n").as_bytes()).await.is_ok() {
                            let mut reader = BufReader::new(stream);
                            let mut resp = String::new();
                            if reader.read_line(&mut resp).await.is_ok() {
                                if let Ok(v) = serde_json::from_str::<Value>(resp.trim()) {
                                    if let Some(st) = v.get("state") {
                                        if let Ok(snap) = serde_json::from_value::<WorkspaceSnapshot>(st.clone()) {
                                            let _ = ui_tx.send(DaemonUiEvent::Snapshot(snap));
                                        }
                                    } else if v.get("ok").and_then(Value::as_bool) == Some(false) {
                                        if let Some(err) = v.get("error").and_then(Value::as_str) {
                                            let _ = ui_tx.send(DaemonUiEvent::Error(err.to_string()));
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => {
                        let _ = ui_tx.send(DaemonUiEvent::Error(format!("Daemon unavailable: {e}")));
                    }
                }
            }
        });
    });
    cmd_tx
}
