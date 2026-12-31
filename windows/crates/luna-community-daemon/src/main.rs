mod daemon;
mod win_sec;

use std::io::Read;
use std::path::PathBuf;

use clap::{Parser, Subcommand};
use luna_win_core::SmokeRunner;
use serde_json::{json, Value};
use zeroize::{Zeroize, Zeroizing};

use crate::daemon::{run_server, DaemonState};

#[derive(Parser)]
#[command(name = "luna-community-daemon", about = "Headless Luna Translator Windows community daemon, CLI & smoke runner")]
struct Cli {
    /// Run headless end-to-end simulation smoke test (matches macOS LunaCommunityMac --smoke)
    #[arg(long)]
    smoke: bool,

    /// Workspace URL used with --smoke
    #[arg(long, default_value = "http://localhost:8088")]
    url: String,

    /// Workspace password (defaults to ADMIN_PASSWORD env var; hidden from --help)
    #[arg(long, env = "ADMIN_PASSWORD", hide_env_values = true, default_value = "")]
    password: String,

    /// Read --smoke password from stdin instead of command-line arguments
    #[arg(long)]
    password_stdin: bool,

    /// Override daemon Windows Named Pipe path (e.g. \\.\pipe\luna-community-daemon-custom)
    #[arg(long, alias = "socket", global = true)]
    pipe: Option<String>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the headless Named Pipe daemon
    Serve {
        /// Force headless fake audio backend (no WASAPI hardware needed)
        #[arg(long)]
        fake_audio: bool,
        /// Explicit path to luna-audio-helper.exe binary
        #[arg(long)]
        helper_path: Option<PathBuf>,
    },
    /// Show current daemon state
    Status,
    /// Connect the daemon to a self-hosted workspace
    Connect {
        #[arg(long, default_value = "http://localhost:8088")]
        url: String,
        #[arg(long, env = "ADMIN_PASSWORD", hide_env_values = true, default_value = "")]
        password: String,
        /// Read password from stdin instead of command-line arguments
        #[arg(long)]
        password_stdin: bool,
    },
    /// Disconnect from the active workspace
    Disconnect,
    /// Configure provider, languages, audio source, overlay mode, or WAV input
    Configure {
        #[arg(long)]
        provider: Option<String>,
        #[arg(long)]
        source: Option<String>,
        #[arg(long)]
        target: Option<String>,
        #[arg(long)]
        audio_source: Option<String>,
        #[arg(long)]
        subtitle_display: Option<String>,
        #[arg(long)]
        input_wav: Option<String>,
        #[arg(long)]
        clear_input_wav: bool,
    },
    /// Start live interpreting or simulation sample
    Start {
        #[arg(long)]
        sample: bool,
    },
    /// Gracefully stop the active interpreting stream
    Stop,
    /// Cancel immediately
    Cancel,
    /// Toggle or set translated audio mute
    Mute {
        #[arg(long)]
        on: bool,
        #[arg(long)]
        off: bool,
    },
    /// Stream live bilingual captions in the terminal
    Watch {
        /// Exit automatically when a session reaches finished state
        #[arg(long)]
        until_finished: bool,
    },
}

#[cfg(windows)]
async fn open_pipe_client(pipe_name: &str) -> Result<tokio::net::windows::named_pipe::NamedPipeClient, String> {
    use std::os::windows::io::AsRawHandle;
    use std::time::{Duration, Instant};
    use tokio::net::windows::named_pipe::ClientOptions;
    let validated = luna_win_core::validate_pipe_name(pipe_name)?;
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        match ClientOptions::new().open(&validated) {
            Ok(c) => {
                crate::win_sec::verify_pipe_server_same_user(c.as_raw_handle())?;
                return Ok(c);
            }
            Err(e) if e.raw_os_error() == Some(231 /* ERROR_PIPE_BUSY */) && Instant::now() < deadline => {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            Err(e) => return Err(format!("failed to connect to daemon {validated}: {e}")),
        }
    }
}

#[cfg(windows)]
async fn send_rpc(pipe: &str, payload: &Value) -> Result<Value, String> {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    let mut stream = open_pipe_client(pipe).await?;
    let line = serde_json::to_string(payload).map_err(|e| e.to_string())?;
    stream
        .write_all(format!("{line}\n").as_bytes())
        .await
        .map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(stream);
    let mut resp = String::new();
    reader.read_line(&mut resp).await.map_err(|e| e.to_string())?;
    serde_json::from_str(resp.trim()).map_err(|e| format!("invalid daemon response: {e}"))
}

#[cfg(not(windows))]
async fn send_rpc(_pipe: &str, _payload: &Value) -> Result<Value, String> {
    Err("Windows Named Pipe RPC only runs on Windows".into())
}

#[cfg(windows)]
async fn run_watch(pipe: &str, until_finished: bool) -> Result<(), String> {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    let mut stream = open_pipe_client(pipe).await?;
    stream
        .write_all(b"{\"cmd\":\"subscribe\"}\n")
        .await
        .map_err(|e| e.to_string())?;
    let mut lines = BufReader::new(stream).lines();
    let mut last_orig = String::new();
    let mut last_trans = String::new();
    let mut last_phase = String::new();
    let mut saw_streaming = false;

    while let Ok(Some(line)) = lines.next_line().await {
        let Ok(msg) = serde_json::from_str::<Value>(&line) else { continue };
        let Some(state) = msg.get("state") else { continue };
        let phase = state.get("phase").and_then(Value::as_str).unwrap_or("");
        let orig = state.pointer("/original/text").and_then(Value::as_str).unwrap_or("");
        let trans = state.pointer("/translation/text").and_then(Value::as_str).unwrap_or("");
        let finished = state.get("finished").and_then(Value::as_bool).unwrap_or(false);
        let chunks = state.get("receivedAudioChunks").and_then(Value::as_u64).unwrap_or(0);

        if phase != last_phase {
            println!("[PHASE] {phase}");
            last_phase = phase.to_string();
        }
        if matches!(phase, "starting" | "streaming" | "finishing") {
            saw_streaming = true;
        }
        if orig != last_orig && !orig.is_empty() {
            println!("[ORIGINAL] {orig}");
            last_orig = orig.to_string();
        }
        if trans != last_trans && !trans.is_empty() {
            println!("[TRANSLATION] {trans}");
            last_trans = trans.to_string();
        }
        if until_finished && finished && (saw_streaming || !orig.is_empty() || !trans.is_empty()) {
            println!("[DONE] receivedAudioChunks={chunks}");
            return Ok(());
        }
        if let Some(err) = state.get("error").and_then(Value::as_str) {
            if !err.is_empty() && until_finished && phase == "ready" {
                return Err(err.to_string());
            }
        }
    }
    Ok(())
}

#[cfg(not(windows))]
async fn run_watch(_pipe: &str, _until_finished: bool) -> Result<(), String> {
    Err("Windows Named Pipe watch only runs on Windows".into())
}

#[tokio::main]
async fn main() {
    let mut cli = Cli::parse();
    if cli.smoke {
        if cli.password_stdin {
            let mut buf = Zeroizing::new(String::new());
            if let Err(e) = std::io::stdin().read_to_string(&mut buf) {
                eprintln!("failed to read password from stdin: {e}");
                std::process::exit(1);
            }
            cli.password.zeroize();
            cli.password = buf
                .trim_end_matches(&['\r', '\n'][..])
                .trim_start_matches('\u{feff}')
                .to_string();
        }
        let pw = Zeroizing::new(std::mem::take(&mut cli.password));
        match SmokeRunner::run(&cli.url, &pw).await {
            Ok(res) => {
                let val = serde_json::to_value(&res).unwrap();
                println!("{}", serde_json::to_string(&val).unwrap());
                std::process::exit(if res.ok { 0 } else { 2 });
            }
            Err(err) => {
                eprintln!("smoke failed: {err}");
                std::process::exit(1);
            }
        }
    }

    let pipe = cli.pipe.unwrap_or_else(win_sec::default_pipe_name);
    match cli.command {
        Some(Commands::Serve { fake_audio, helper_path }) => {
            let state = DaemonState::new(fake_audio, helper_path);
            if let Err(err) = run_server(pipe, state).await {
                eprintln!("[luna-community-daemon] {err}");
                std::process::exit(1);
            }
        }
        None => {
            let state = DaemonState::new(false, None);
            if let Err(err) = run_server(pipe, state).await {
                eprintln!("[luna-community-daemon] {err}");
                std::process::exit(1);
            }
        }
        Some(Commands::Status) => match send_rpc(&pipe, &json!({ "cmd": "status" })).await {
            Ok(v) => {
                println!("{}", serde_json::to_string_pretty(&v).unwrap());
                std::process::exit(if v.get("ok").and_then(Value::as_bool) == Some(true) { 0 } else { 1 });
            }
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        },
        Some(Commands::Connect { url, mut password, password_stdin }) => {
            if password_stdin {
                let mut buf = Zeroizing::new(String::new());
                if let Err(e) = std::io::stdin().read_to_string(&mut buf) {
                    password.zeroize();
                    eprintln!("failed to read password from stdin: {e}");
                    std::process::exit(1);
                }
                password.zeroize();
                let cleaned = buf
                    .trim_end_matches(&['\r', '\n'][..])
                    .trim_start_matches('\u{feff}');
                password = cleaned.to_string();
            }
            let mut payload = json!({ "cmd": "connect", "url": url, "password": password.as_str() });
            password.zeroize();
            let res = send_rpc(&pipe, &payload).await;
            if let Some(map) = payload.as_object_mut() {
                if let Some(Value::String(pw)) = map.get_mut("password") {
                    pw.zeroize();
                }
            }
            match res {
                Ok(v) => {
                    println!("{}", serde_json::to_string_pretty(&v).unwrap());
                    std::process::exit(if v.get("ok").and_then(Value::as_bool) == Some(true) { 0 } else { 1 });
                }
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            }
        }
        Some(Commands::Disconnect) => match send_rpc(&pipe, &json!({ "cmd": "disconnect" })).await {
            Ok(v) => {
                println!("{}", serde_json::to_string_pretty(&v).unwrap());
                std::process::exit(if v.get("ok").and_then(Value::as_bool) == Some(true) { 0 } else { 1 });
            }
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        },
        Some(Commands::Configure {
            provider,
            source,
            target,
            audio_source,
            subtitle_display,
            input_wav,
            clear_input_wav,
        }) => {
            let mut payload = json!({ "cmd": "configure" });
            if let Some(v) = provider { payload["provider"] = json!(v); }
            if let Some(v) = source { payload["source"] = json!(v); }
            if let Some(v) = target { payload["target"] = json!(v); }
            if let Some(v) = audio_source { payload["audioSource"] = json!(v); }
            if let Some(v) = subtitle_display { payload["subtitleDisplay"] = json!(v); }
            if let Some(v) = input_wav { payload["inputWav"] = json!(v); }
            if clear_input_wav { payload["clearInputWav"] = json!(true); }
            match send_rpc(&pipe, &payload).await {
                Ok(v) => {
                    println!("{}", serde_json::to_string_pretty(&v).unwrap());
                    std::process::exit(if v.get("ok").and_then(Value::as_bool) == Some(true) { 0 } else { 1 });
                }
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            }
        }
        Some(Commands::Start { sample }) => match send_rpc(&pipe, &json!({ "cmd": "start", "sample": sample })).await {
            Ok(v) => {
                println!("{}", serde_json::to_string_pretty(&v).unwrap());
                std::process::exit(if v.get("ok").and_then(Value::as_bool) == Some(true) { 0 } else { 1 });
            }
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        },
        Some(Commands::Stop) => match send_rpc(&pipe, &json!({ "cmd": "stop" })).await {
            Ok(v) => {
                println!("{}", serde_json::to_string_pretty(&v).unwrap());
                std::process::exit(if v.get("ok").and_then(Value::as_bool) == Some(true) { 0 } else { 1 });
            }
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        },
        Some(Commands::Cancel) => match send_rpc(&pipe, &json!({ "cmd": "cancel" })).await {
            Ok(v) => {
                println!("{}", serde_json::to_string_pretty(&v).unwrap());
                std::process::exit(if v.get("ok").and_then(Value::as_bool) == Some(true) { 0 } else { 1 });
            }
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        },
        Some(Commands::Mute { on, off }) => {
            let mut payload = json!({ "cmd": "mute" });
            if on { payload["muted"] = json!(true); }
            else if off { payload["muted"] = json!(false); }
            match send_rpc(&pipe, &payload).await {
                Ok(v) => {
                    println!("{}", serde_json::to_string_pretty(&v).unwrap());
                    std::process::exit(if v.get("ok").and_then(Value::as_bool) == Some(true) { 0 } else { 1 });
                }
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            }
        }
        Some(Commands::Watch { until_finished }) => {
            if let Err(e) = run_watch(&pipe, until_finished).await {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
    }
}
