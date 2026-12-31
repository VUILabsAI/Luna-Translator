use serde_json::Value;
use thiserror::Error;

pub const DEFAULT_PLAYBACK_SAMPLE_RATE: u32 = 24_000;
pub const HELPER_CAPABILITY_ECHO_CANCELLATION: &str = "echoCancellation";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureSource {
    Mic,
    System,
    Dual,
}

impl CaptureSource {
    /// Accepts canonical names plus Electron-side aliases (`microphone`, `both`).
    pub fn from_wire_name(value: &str) -> Option<Self> {
        match value {
            "mic" | "microphone" => Some(Self::Mic),
            "system" => Some(Self::System),
            "dual" | "both" => Some(Self::Dual),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mic => "mic",
            Self::System => "system",
            Self::Dual => "dual",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ControlCommand {
    Start {
        source: CaptureSource,
        input_device: Option<String>,
        exclude_pids: Vec<i32>,
        echo_cancellation: bool,
    },
    Stop,
    ListDevices,
    Play {
        sample_rate: u32,
        volume: Option<f32>,
    },
    ClearPlayback,
    SetOutput {
        device: Option<String>,
    },
    SetVolume(f32),
    Ping,
    IslandUpdate(Value),
    IslandConfig(Value),
    IslandExitFullscreen {
        display_id: u32,
        session_id: String,
    },
}

#[derive(Debug, Clone)]
pub struct ControlRequest {
    pub command: ControlCommand,
    /// Optional correlation id echoed back as `{id, ok, ...}`.
    pub id: Option<Value>,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[error("{code}: {message}")]
pub struct ControlParseError {
    pub code: &'static str,
    pub message: String,
    pub id: Option<Value>,
}

impl ControlParseError {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            id: None,
        }
    }

    fn with_id(mut self, id: Option<Value>) -> Self {
        self.id = id;
        self
    }
}

pub struct ControlParser;

impl ControlParser {
    pub fn parse(payload: &[u8]) -> Result<ControlRequest, ControlParseError> {
        let value: Value = serde_json::from_slice(payload)
            .map_err(|_| ControlParseError::new("bad_json", "control payload is not a JSON object"))?;
        let obj = value
            .as_object()
            .ok_or_else(|| ControlParseError::new("bad_json", "control payload is not a JSON object"))?;
        let id = obj.get("id").cloned().filter(|v| !v.is_null());
        let cmd = obj
            .get("cmd")
            .and_then(Value::as_str)
            .ok_or_else(|| ControlParseError::new("bad_command", "missing string field 'cmd'").with_id(id.clone()))?;
        let command = Self::parse_command(cmd, obj).map_err(|e| e.with_id(id.clone()))?;
        Ok(ControlRequest { command, id })
    }

    fn parse_command(
        cmd: &str,
        obj: &serde_json::Map<String, Value>,
    ) -> Result<ControlCommand, ControlParseError> {
        match cmd {
            "start" | "startCapture" => {
                let raw_source = obj.get("source").and_then(Value::as_str).unwrap_or("mic");
                let source = CaptureSource::from_wire_name(raw_source)
                    .ok_or_else(|| ControlParseError::new("bad_command", format!("unknown source '{raw_source}'")))?;
                let input_device = non_empty(obj.get("inputDevice"));
                let exclude_pids = obj
                    .get("excludePids")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_i64().and_then(|n| i32::try_from(n).ok()))
                            .collect()
                    })
                    .unwrap_or_default();
                // Match macOS strict boolean handling: `"yes"` is NOT true.
                let echo_cancellation = obj
                    .get("echoCancellation")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                Ok(ControlCommand::Start {
                    source,
                    input_device,
                    exclude_pids,
                    echo_cancellation,
                })
            }
            "stop" | "stopCapture" => Ok(ControlCommand::Stop),
            "listDevices" => Ok(ControlCommand::ListDevices),
            "play" | "setPlaybackFormat" => {
                let sample_rate = match obj.get("sampleRate") {
                    None | Some(Value::Null) => DEFAULT_PLAYBACK_SAMPLE_RATE,
                    Some(v) => {
                        let raw = v.as_i64().ok_or_else(|| {
                            ControlParseError::new("bad_command", "sampleRate must be an integer")
                        })?;
                        u32::try_from(raw).map_err(|_| {
                            ControlParseError::new("bad_command", format!("sampleRate {raw} out of range"))
                        })?
                    }
                };
                if !(8_000..=192_000).contains(&sample_rate) {
                    return Err(ControlParseError::new(
                        "bad_command",
                        format!("sampleRate {sample_rate} out of range"),
                    ));
                }
                let volume = obj
                    .get("volume")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);
                Ok(ControlCommand::Play { sample_rate, volume })
            }
            "clearPlayback" => Ok(ControlCommand::ClearPlayback),
            "setOutput" | "setOutputDevice" => {
                let val = obj.get("device").or_else(|| obj.get("deviceId"));
                Ok(ControlCommand::SetOutput {
                    device: non_empty(val),
                })
            }
            "setVolume" => {
                let volume = obj
                    .get("volume")
                    .and_then(Value::as_f64)
                    .ok_or_else(|| ControlParseError::new("bad_command", "setVolume needs numeric 'volume'"))?;
                Ok(ControlCommand::SetVolume(volume as f32))
            }
            "ping" => Ok(ControlCommand::Ping),
            "island.update" => {
                let snapshot = obj
                    .get("snapshot")
                    .filter(|v| v.is_object())
                    .cloned()
                    .ok_or_else(|| ControlParseError::new("bad_command", "island.update needs object 'snapshot'"))?;
                Ok(ControlCommand::IslandUpdate(snapshot))
            }
            "island.config" => {
                if !obj.get("visible").is_some_and(Value::is_boolean) {
                    return Err(ControlParseError::new(
                        "bad_command",
                        "island.config needs boolean 'visible'",
                    ));
                }
                if let Some(display) = obj.get("display").and_then(Value::as_str) {
                    if !matches!(display, "source" | "translation" | "bilingual") {
                        return Err(ControlParseError::new(
                            "bad_command",
                            format!("unknown display '{display}'"),
                        ));
                    }
                }
                Ok(ControlCommand::IslandConfig(Value::Object(obj.clone())))
            }
            "island.exitFullscreen" => {
                let display_id = obj
                    .get("displayId")
                    .and_then(Value::as_u64)
                    .and_then(|v| u32::try_from(v).ok())
                    .ok_or_else(|| {
                        ControlParseError::new(
                            "bad_command",
                            "island.exitFullscreen needs a displayId and sessionId",
                        )
                    })?;
                let session_id = obj
                    .get("sessionId")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| {
                        ControlParseError::new(
                            "bad_command",
                            "island.exitFullscreen needs a displayId and sessionId",
                        )
                    })?;
                Ok(ControlCommand::IslandExitFullscreen {
                    display_id,
                    session_id: session_id.to_string(),
                })
            }
            other => Err(ControlParseError::new(
                "unknown_command",
                format!("unknown cmd '{other}'"),
            )),
        }
    }
}

fn non_empty(value: Option<&Value>) -> Option<String> {
    let s = value.and_then(Value::as_str)?;
    if s.is_empty() || s == "default" {
        None
    } else {
        Some(s.to_string())
    }
}
