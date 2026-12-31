use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use zeroize::Zeroize;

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

#[cfg(windows)]
fn sid_from_token(token: windows::Win32::Foundation::HANDLE) -> Result<String, String> {
    use std::ffi::c_void;
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows::Win32::Security::{GetTokenInformation, TokenUser, TOKEN_USER};

    unsafe {
        let mut needed = 0u32;
        let _ = GetTokenInformation(token, TokenUser, None, 0, &mut needed);
        if needed == 0 {
            return Err("GetTokenInformation returned 0 bytes".into());
        }
        let mut buf = vec![0u8; needed as usize];
        GetTokenInformation(
            token,
            TokenUser,
            Some(buf.as_mut_ptr() as *mut c_void),
            needed,
            &mut needed,
        )
        .map_err(|e| format!("GetTokenInformation(TokenUser) failed: {e}"))?;

        let user = &*(buf.as_ptr() as *const TOKEN_USER);
        let mut sid_str = PWSTR::null();
        ConvertSidToStringSidW(user.User.Sid, &mut sid_str)
            .map_err(|e| format!("ConvertSidToStringSidW failed: {e}"))?;
        let out = sid_str.to_string().unwrap_or_default();
        let _ = LocalFree(HLOCAL(sid_str.0 as *mut c_void));
        if out.is_empty() {
            Err("empty SID string".into())
        } else {
            Ok(out)
        }
    }
}

#[cfg(windows)]
fn current_user_sid_string() -> Result<String, String> {
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Security::TOKEN_QUERY;
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)
            .map_err(|e| format!("OpenProcessToken failed: {e}"))?;
        let res = sid_from_token(token);
        let _ = CloseHandle(token);
        res
    }
}

/// Verifies the connected Named Pipe server runs under the exact same Windows user SID
/// before transmitting any workspace credentials.
#[cfg(windows)]
fn verify_pipe_server_same_user(raw_handle: *mut std::ffi::c_void) -> Result<(), String> {
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Security::TOKEN_QUERY;
    use windows::Win32::System::Pipes::GetNamedPipeServerProcessId;
    use windows::Win32::System::Threading::{
        OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    let expected_sid = current_user_sid_string()?;
    unsafe {
        let mut server_pid = 0u32;
        GetNamedPipeServerProcessId(HANDLE(raw_handle), &mut server_pid)
            .map_err(|e| format!("GetNamedPipeServerProcessId failed: {e}"))?;
        let proc_h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, server_pid)
            .map_err(|e| format!("OpenProcess(server pid={server_pid}) failed: {e}"))?;
        let mut tok = HANDLE::default();
        let tok_res = OpenProcessToken(proc_h, TOKEN_QUERY, &mut tok);
        let _ = CloseHandle(proc_h);
        tok_res.map_err(|e| format!("OpenProcessToken(server pid={server_pid}) failed: {e}"))?;
        let sid_res = sid_from_token(tok);
        let _ = CloseHandle(tok);
        let server_sid = sid_res?;
        if server_sid != expected_sid {
            return Err(format!(
                "refusing pipe server owned by unexpected SID (pid={server_pid})"
            ));
        }
        Ok(())
    }
}

pub fn default_pipe_name() -> String {
    #[cfg(windows)]
    let key = current_user_sid_string()
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_else(|_| "default".into());
    #[cfg(not(windows))]
    let key = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| "default".into());
    luna_win_core::default_daemon_pipe_name(&key)
}

fn find_daemon_binary() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let sibling = dir.join("luna-community-daemon.exe");
            if sibling.exists() {
                return Some(sibling);
            }
        }
    }
    None
}

#[derive(Debug, Clone)]
pub enum DaemonUiEvent {
    Snapshot(WorkspaceSnapshot),
    Error(String),
}

fn wipe_json_password(val: &mut Value) {
    if let Some(map) = val.as_object_mut() {
        if let Some(Value::String(pw)) = map.get_mut("password") {
            pw.zeroize();
        }
    }
}

/// Runs a dedicated single-thread Tokio runtime that owns all Named Pipe opens
/// (never calling `tokio::net::windows::named_pipe::ClientOptions::open` outside a reactor!),
/// auto-spawns a local sibling `luna-community-daemon.exe` if needed, authenticates the
/// pipe server SID, subscribes to pushed state snapshots, and dispatches RPC commands.
pub fn start_daemon_bridge<F>(
    raw_pipe_name: String,
    queue: Arc<Mutex<Vec<DaemonUiEvent>>>,
    notify: F,
) -> (tokio::sync::mpsc::UnboundedSender<Value>, Arc<Mutex<Option<std::process::Child>>>)
where
    F: Fn() + Send + Sync + 'static,
{
    let (cmd_tx, mut cmd_rx) = tokio::sync::mpsc::unbounded_channel::<Value>();
    let spawned_slot: Arc<Mutex<Option<std::process::Child>>> = Arc::new(Mutex::new(None));
    let spawned_thread = spawned_slot.clone();
    let notify = Arc::new(notify);

    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");
        rt.block_on(async move {
            #[cfg(windows)]
            {
                use std::os::windows::io::AsRawHandle;
                use std::os::windows::process::CommandExt;
                use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
                use tokio::net::windows::named_pipe::ClientOptions;

                let push_evt = |q: &Arc<Mutex<Vec<DaemonUiEvent>>>, n: &Arc<F>, ev: DaemonUiEvent| {
                    if let Ok(mut g) = q.lock() {
                        // Coalesce excessive buffered snapshots to prevent unbounded UI queue growth.
                        if matches!(ev, DaemonUiEvent::Snapshot(_)) && g.len() > 32 {
                            g.retain(|item| !matches!(item, DaemonUiEvent::Snapshot(_)));
                        }
                        g.push(ev);
                    }
                    n();
                };

                let pipe_name = match luna_win_core::validate_pipe_name(&raw_pipe_name) {
                    Ok(p) => p,
                    Err(e) => {
                        push_evt(&queue, &notify, DaemonUiEvent::Error(format!("Invalid pipe name: {e}")));
                        while let Some(mut v) = cmd_rx.recv().await {
                            wipe_json_password(&mut v);
                        }
                        return;
                    }
                };

                let open_verified = |name: &str| -> Result<tokio::net::windows::named_pipe::NamedPipeClient, String> {
                    let client = ClientOptions::new()
                        .open(name)
                        .map_err(|e| format!("open pipe {name}: {e}"))?;
                    if let Err(e) = verify_pipe_server_same_user(client.as_raw_handle()) {
                        return Err(e);
                    }
                    Ok(client)
                };

                // Auto-spawn daemon inside the Tokio reactor if unreachable.
                if open_verified(&pipe_name).is_err() {
                    if let Some(bin) = find_daemon_binary() {
                        let mut cmd = Command::new(bin);
                        cmd.arg("--pipe").arg(&pipe_name).arg("serve");
                        cmd.stdin(Stdio::null())
                            .stdout(Stdio::null())
                            .stderr(Stdio::inherit());
                        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
                        match cmd.spawn() {
                            Ok(mut child) => {
                                let mut connected = false;
                                let deadline = Instant::now() + Duration::from_secs(4);
                                while Instant::now() < deadline {
                                    if open_verified(&pipe_name).is_ok() {
                                        connected = true;
                                        break;
                                    }
                                    if child.try_wait().ok().flatten().is_some() {
                                        break;
                                    }
                                    tokio::time::sleep(Duration::from_millis(50)).await;
                                }
                                if connected {
                                    if let Ok(mut g) = spawned_thread.lock() {
                                        *g = Some(child);
                                    }
                                } else {
                                    let _ = child.kill();
                                    let _ = child.wait();
                                    push_evt(
                                        &queue,
                                        &notify,
                                        DaemonUiEvent::Error("Timed out starting luna-community-daemon.exe".into()),
                                    );
                                }
                            }
                            Err(e) => {
                                push_evt(
                                    &queue,
                                    &notify,
                                    DaemonUiEvent::Error(format!("Failed to spawn daemon: {e}")),
                                );
                            }
                        }
                    } else {
                        push_evt(
                            &queue,
                            &notify,
                            DaemonUiEvent::Error("luna-community-daemon.exe not found next to executable".into()),
                        );
                    }
                }

                let pipe_sub = pipe_name.clone();
                let queue_sub = queue.clone();
                let notify_sub = notify.clone();
                tokio::spawn(async move {
                    loop {
                        match ClientOptions::new().open(&pipe_sub) {
                            Ok(mut stream) => {
                                if let Err(e) = verify_pipe_server_same_user(stream.as_raw_handle()) {
                                    push_evt(&queue_sub, &notify_sub, DaemonUiEvent::Error(e));
                                    tokio::time::sleep(Duration::from_millis(1000)).await;
                                    continue;
                                }
                                if stream.write_all(b"{\"cmd\":\"subscribe\"}\n").await.is_err() {
                                    tokio::time::sleep(Duration::from_millis(300)).await;
                                    continue;
                                }
                                let mut lines = BufReader::new(stream).lines();
                                while let Ok(Some(line)) = lines.next_line().await {
                                    if line.len() > 2 * 1024 * 1024 {
                                        break;
                                    }
                                    if let Ok(v) = serde_json::from_str::<Value>(&line) {
                                        if let Some(st) = v.get("state") {
                                            if let Ok(snap) = serde_json::from_value::<WorkspaceSnapshot>(st.clone()) {
                                                push_evt(&queue_sub, &notify_sub, DaemonUiEvent::Snapshot(snap));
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

                while let Some(mut payload) = cmd_rx.recv().await {
                    let mut line = serde_json::to_string(&payload).unwrap_or_default();
                    wipe_json_password(&mut payload);
                    let send_res = async {
                        let mut stream = ClientOptions::new()
                            .open(&pipe_name)
                            .map_err(|e| format!("Daemon unavailable: {e}"))?;
                        verify_pipe_server_same_user(stream.as_raw_handle())?;
                        stream
                            .write_all(format!("{line}\n").as_bytes())
                            .await
                            .map_err(|e| format!("Daemon write failed: {e}"))?;
                        line.zeroize();
                        let mut reader = BufReader::new(stream);
                        let mut resp = String::new();
                        let read_res = tokio::time::timeout(
                            Duration::from_secs(15),
                            reader.read_line(&mut resp),
                        )
                        .await
                        .map_err(|_| "Daemon RPC timed out".to_string())?
                        .map_err(|e| format!("Daemon read failed: {e}"))?;
                        if read_res == 0 {
                            return Err("Daemon closed connection".into());
                        }
                        Ok::<String, String>(resp)
                    }
                    .await;
                    line.zeroize();

                    match send_res {
                        Ok(resp) => {
                            if let Ok(v) = serde_json::from_str::<Value>(resp.trim()) {
                                if let Some(st) = v.get("state") {
                                    if let Ok(snap) = serde_json::from_value::<WorkspaceSnapshot>(st.clone()) {
                                        push_evt(&queue, &notify, DaemonUiEvent::Snapshot(snap));
                                    }
                                } else if v.get("ok").and_then(Value::as_bool) == Some(false) {
                                    if let Some(err) = v.get("error").and_then(Value::as_str) {
                                        push_evt(&queue, &notify, DaemonUiEvent::Error(err.to_string()));
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            push_evt(&queue, &notify, DaemonUiEvent::Error(e));
                        }
                    }
                }
            }
            #[cfg(not(windows))]
            {
                let _ = (raw_pipe_name, queue, notify, spawned_thread, cmd_rx.recv().await);
            }
        });
    });

    (cmd_tx, spawned_slot)
}
