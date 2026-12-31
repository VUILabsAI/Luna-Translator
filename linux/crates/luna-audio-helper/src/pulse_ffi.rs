use std::ffi::{CStr, CString};
use std::path::Path;
use std::process::Command;
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

use serde_json::{json, Value};

pub const PA_SAMPLE_S16LE: i32 = 3;
pub const PA_STREAM_PLAYBACK: i32 = 1;
pub const PA_STREAM_RECORD: i32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PaSampleSpec {
    pub format: i32,
    pub rate: u32,
    pub channels: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PaBufferAttr {
    pub maxlength: u32,
    pub tlength: u32,
    pub prebuf: u32,
    pub minreq: u32,
    pub fragsize: u32,
}

type FnPaSimpleNew = unsafe extern "C" fn(
    server: *const libc::c_char,
    name: *const libc::c_char,
    dir: i32,
    dev: *const libc::c_char,
    stream_name: *const libc::c_char,
    ss: *const PaSampleSpec,
    map: *const libc::c_void,
    attr: *const PaBufferAttr,
    error: *mut i32,
) -> *mut libc::c_void;

type FnPaSimpleRead = unsafe extern "C" fn(
    s: *mut libc::c_void,
    data: *mut libc::c_void,
    bytes: usize,
    error: *mut i32,
) -> i32;

type FnPaSimpleWrite = unsafe extern "C" fn(
    s: *mut libc::c_void,
    data: *const libc::c_void,
    bytes: usize,
    error: *mut i32,
) -> i32;

type FnPaSimpleDrain = unsafe extern "C" fn(s: *mut libc::c_void, error: *mut i32) -> i32;
type FnPaSimpleFlush = unsafe extern "C" fn(s: *mut libc::c_void, error: *mut i32) -> i32;
type FnPaSimpleFree = unsafe extern "C" fn(s: *mut libc::c_void);
type FnPaStrError = unsafe extern "C" fn(error: i32) -> *const libc::c_char;

struct PulseLib {
    _handle: *mut libc::c_void,
    simple_new: FnPaSimpleNew,
    simple_read: FnPaSimpleRead,
    simple_write: FnPaSimpleWrite,
    simple_drain: FnPaSimpleDrain,
    simple_flush: FnPaSimpleFlush,
    simple_free: FnPaSimpleFree,
    strerror: FnPaStrError,
}

unsafe impl Send for PulseLib {}
unsafe impl Sync for PulseLib {}

static PULSE_LIB: OnceLock<Result<PulseLib, String>> = OnceLock::new();

fn load_symbol<T: Copy>(handle: *mut libc::c_void, name: &str) -> Result<T, String> {
    let cname = CString::new(name).map_err(|_| format!("invalid symbol {name}"))?;
    let ptr = unsafe { libc::dlsym(handle, cname.as_ptr()) };
    if ptr.is_null() {
        return Err(format!("missing symbol {name} in libpulse-simple.so.0"));
    }
    Ok(unsafe { std::mem::transmute_copy::<*mut libc::c_void, T>(&ptr) })
}

fn pulse_lib() -> Result<&'static PulseLib, String> {
    PULSE_LIB
        .get_or_init(|| {
            let candidates = ["libpulse-simple.so.0", "libpulse-simple.so"];
            let mut last_err = String::from("libpulse-simple.so.0 not found");
            let mut handle = ptr::null_mut();
            for lib in candidates {
                let cname = CString::new(lib).unwrap();
                handle = unsafe { libc::dlopen(cname.as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL) };
                if !handle.is_null() {
                    break;
                }
                let err_ptr = unsafe { libc::dlerror() };
                if !err_ptr.is_null() {
                    last_err = unsafe { CStr::from_ptr(err_ptr) }.to_string_lossy().into_owned();
                }
            }
            if handle.is_null() {
                return Err(last_err);
            }
            Ok(PulseLib {
                _handle: handle,
                simple_new: load_symbol(handle, "pa_simple_new")?,
                simple_read: load_symbol(handle, "pa_simple_read")?,
                simple_write: load_symbol(handle, "pa_simple_write")?,
                simple_drain: load_symbol(handle, "pa_simple_drain")?,
                simple_flush: load_symbol(handle, "pa_simple_flush")?,
                simple_free: load_symbol(handle, "pa_simple_free")?,
                strerror: load_symbol(handle, "pa_strerror")?,
            })
        })
        .as_ref()
        .map_err(Clone::clone)
}

pub fn is_library_available() -> bool {
    pulse_lib().is_ok()
}

/// Auto-detects `PULSE_SERVER`, including Windows WSLg `/mnt/wslg/PulseServer` when
/// running over non-interactive SSH where WSLg variables are not exported.
pub fn resolved_pulse_server() -> Option<String> {
    if let Ok(val) = std::env::var("PULSE_SERVER") {
        let trimmed = val.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    if let Ok(xdg) = std::env::var("XDG_RUNTIME_DIR") {
        let native = Path::new(&xdg).join("pulse").join("native");
        if native.exists() {
            return None; // Standard location works natively.
        }
    }
    let wslg = Path::new("/mnt/wslg/PulseServer");
    if wslg.exists() {
        return Some("unix:/mnt/wslg/PulseServer".to_string());
    }
    None
}

fn pulse_error_string(lib: &PulseLib, code: i32) -> String {
    let p = unsafe { (lib.strerror)(code) };
    if p.is_null() {
        format!("PulseAudio error {code}")
    } else {
        unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
    }
}

pub struct PulseSimpleStream {
    raw: *mut libc::c_void,
    lib: &'static PulseLib,
}

unsafe impl Send for PulseSimpleStream {}

impl PulseSimpleStream {
    pub fn open_record(
        device: Option<&str>,
        stream_name: &str,
        sample_rate: u32,
        channels: u8,
        frag_ms: u32,
    ) -> Result<Self, String> {
        let lib = pulse_lib()?;
        let server_env = resolved_pulse_server();
        let c_server = server_env.as_deref().and_then(|s| CString::new(s).ok());
        let c_app = CString::new("LunaTranslator").unwrap();
        let c_stream = CString::new(stream_name).unwrap_or_else(|_| CString::new("LunaCapture").unwrap());
        let c_dev = match device {
            None | Some("") | Some("default") => None,
            Some(d) => match CString::new(d) {
                Ok(s) => Some(s),
                Err(_) => return Err(format!("invalid PulseAudio device name '{d}'")),
            },
        };
        let ss = PaSampleSpec {
            format: PA_SAMPLE_S16LE,
            rate: sample_rate,
            channels,
        };
        let bytes_per_sec = sample_rate * (channels as u32) * 2;
        let fragsize = (bytes_per_sec / 1000 * frag_ms.max(10)).max(640);
        let attr = PaBufferAttr {
            maxlength: u32::MAX,
            tlength: u32::MAX,
            prebuf: u32::MAX,
            minreq: u32::MAX,
            fragsize,
        };
        let mut err = 0i32;
        let raw = unsafe {
            (lib.simple_new)(
                c_server.as_ref().map_or(ptr::null(), |s| s.as_ptr()),
                c_app.as_ptr(),
                PA_STREAM_RECORD,
                c_dev.as_ref().map_or(ptr::null(), |s| s.as_ptr()),
                c_stream.as_ptr(),
                &ss,
                ptr::null(),
                &attr,
                &mut err,
            )
        };
        if raw.is_null() {
            return Err(pulse_error_string(lib, err));
        }
        Ok(Self { raw, lib })
    }

    pub fn open_playback(
        device: Option<&str>,
        stream_name: &str,
        sample_rate: u32,
        channels: u8,
        latency_ms: u32,
    ) -> Result<Self, String> {
        let lib = pulse_lib()?;
        let server_env = resolved_pulse_server();
        let c_server = server_env.as_deref().and_then(|s| CString::new(s).ok());
        let c_app = CString::new("LunaTranslator").unwrap();
        let c_stream = CString::new(stream_name).unwrap_or_else(|_| CString::new("LunaTTS").unwrap());
        let c_dev = match device {
            None | Some("") | Some("default") => None,
            Some(d) => match CString::new(d) {
                Ok(s) => Some(s),
                Err(_) => return Err(format!("invalid PulseAudio device name '{d}'")),
            },
        };
        let ss = PaSampleSpec {
            format: PA_SAMPLE_S16LE,
            rate: sample_rate,
            channels,
        };
        let bytes_per_sec = sample_rate * (channels as u32) * 2;
        let tlength = (bytes_per_sec / 1000 * latency_ms.max(20)).max(1024);
        let attr = PaBufferAttr {
            maxlength: tlength * 4,
            tlength,
            prebuf: u32::MAX,
            minreq: u32::MAX,
            fragsize: u32::MAX,
        };
        let mut err = 0i32;
        let raw = unsafe {
            (lib.simple_new)(
                c_server.as_ref().map_or(ptr::null(), |s| s.as_ptr()),
                c_app.as_ptr(),
                PA_STREAM_PLAYBACK,
                c_dev.as_ref().map_or(ptr::null(), |s| s.as_ptr()),
                c_stream.as_ptr(),
                &ss,
                ptr::null(),
                &attr,
                &mut err,
            )
        };
        if raw.is_null() {
            return Err(pulse_error_string(lib, err));
        }
        Ok(Self { raw, lib })
    }

    pub fn read(&mut self, buf: &mut [u8]) -> Result<(), String> {
        let mut err = 0i32;
        let rc = unsafe { (self.lib.simple_read)(self.raw, buf.as_mut_ptr() as *mut libc::c_void, buf.len(), &mut err) };
        if rc < 0 {
            Err(pulse_error_string(self.lib, err))
        } else {
            Ok(())
        }
    }

    pub fn write(&mut self, buf: &[u8]) -> Result<(), String> {
        let mut err = 0i32;
        let rc = unsafe { (self.lib.simple_write)(self.raw, buf.as_ptr() as *const libc::c_void, buf.len(), &mut err) };
        if rc < 0 {
            Err(pulse_error_string(self.lib, err))
        } else {
            Ok(())
        }
    }

    pub fn drain(&mut self) -> Result<(), String> {
        let mut err = 0i32;
        let rc = unsafe { (self.lib.simple_drain)(self.raw, &mut err) };
        if rc < 0 {
            Err(pulse_error_string(self.lib, err))
        } else {
            Ok(())
        }
    }

    pub fn flush(&mut self) -> Result<(), String> {
        let mut err = 0i32;
        let rc = unsafe { (self.lib.simple_flush)(self.raw, &mut err) };
        if rc < 0 {
            Err(pulse_error_string(self.lib, err))
        } else {
            Ok(())
        }
    }
}

impl Drop for PulseSimpleStream {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            unsafe { (self.lib.simple_free)(self.raw) };
            self.raw = ptr::null_mut();
        }
    }
}

fn pactl_cmd(args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new("pactl");
    if let Some(server) = resolved_pulse_server() {
        cmd.env("PULSE_SERVER", server);
    }
    let out = cmd
        .args(args)
        .output()
        .map_err(|e| format!("failed to run pactl: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn pactl_info_default(key: &str) -> Option<String> {
    let text = pactl_cmd(&["info"]).ok()?;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix(key) {
            let trimmed = rest.trim();
            if !trimmed.is_empty() && trimmed != "(none)" {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

pub fn pactl_available() -> bool {
    pactl_cmd(&["info"]).is_ok()
}

pub fn list_devices_json(fake_mode: bool) -> Value {
    if fake_mode || !pactl_available() {
        return json!({
            "inputs": [{
                "uid": "fake-input",
                "name": "Headless Fake Microphone",
                "transport": "virtual",
                "isDefault": true,
                "channels": 1
            }],
            "outputs": [{
                "uid": "fake-output",
                "name": "Headless Fake Output",
                "transport": "virtual",
                "isDefault": true,
                "channels": 1,
                "listening": "unknown"
            }],
            "defaultInput": "fake-input",
            "defaultOutput": "fake-output",
            "audioBackend": if fake_mode { "fake" } else { "unavailable" },
            "pulseLibraryAvailable": is_library_available(),
            "pulseServer": resolved_pulse_server(),
        });
    }

    let default_source = pactl_info_default("Default Source:");
    let default_sink = pactl_info_default("Default Sink:");

    let inputs = list_nodes("sources", default_source.as_deref(), false);
    let outputs = list_nodes("sinks", default_sink.as_deref(), true);

    json!({
        "inputs": inputs,
        "outputs": outputs,
        "defaultInput": default_source,
        "defaultOutput": default_sink,
        "audioBackend": "pulse",
        "pulseLibraryAvailable": is_library_available(),
        "pulseServer": resolved_pulse_server(),
    })
}

fn list_nodes(kind: &str, default_name: Option<&str>, is_output: bool) -> Vec<Value> {
    if let Ok(raw) = pactl_cmd(&["-f", "json", "list", kind]) {
        if let Ok(Value::Array(items)) = serde_json::from_str::<Value>(&raw) {
            return items
                .into_iter()
                .filter_map(|item| {
                    let uid = item.get("name")?.as_str()?.to_string();
                    let name = item
                        .get("description")
                        .and_then(Value::as_str)
                        .unwrap_or(&uid)
                        .to_string();
                    let channels = item
                        .get("channel_map")
                        .and_then(Value::as_str)
                        .map(|m| m.split(',').filter(|s| !s.is_empty()).count().max(1))
                        .unwrap_or(2);
                    let props = item.get("properties");
                    let transport = classify_transport(&uid, &name, props);
                    let mut obj = json!({
                        "uid": uid,
                        "name": name,
                        "transport": transport,
                        "isDefault": default_name == Some(uid.as_str()),
                        "channels": channels,
                    });
                    if is_output {
                        let listening = classify_listening(transport, &name, item.get("active_port").and_then(Value::as_str));
                        obj["listening"] = json!(listening);
                    }
                    Some(obj)
                })
                .collect();
        }
    }

    // Fallback: `pactl list short sources|sinks`
    let Ok(raw) = pactl_cmd(&["list", "short", kind]) else {
        return Vec::new();
    };
    raw.lines()
        .filter_map(|line| {
            let mut cols = line.split('\t');
            let _idx = cols.next()?;
            let uid = cols.next()?.trim().to_string();
            let driver = cols.next().unwrap_or("");
            let spec = cols.next().unwrap_or("");
            let channels = spec
                .split_whitespace()
                .find_map(|tok| tok.strip_suffix("ch").and_then(|n| n.parse::<usize>().ok()))
                .unwrap_or(2);
            let transport = classify_transport(&uid, driver, None);
            let mut obj = json!({
                "uid": uid,
                "name": uid,
                "transport": transport,
                "isDefault": default_name == Some(uid.as_str()),
                "channels": channels,
            });
            if is_output {
                obj["listening"] = json!(classify_listening(transport, &uid, None));
            }
            Some(obj)
        })
        .collect()
}

fn classify_transport(uid: &str, name: &str, props: Option<&Value>) -> &'static str {
    let bus = props
        .and_then(|p| p.get("device.bus"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    let combined = format!("{uid} {name} {bus}").to_ascii_lowercase();
    if combined.contains("bluez") || combined.contains("bluetooth") {
        "bluetooth"
    } else if combined.contains("usb") {
        "usb"
    } else if combined.contains("hdmi") {
        "hdmi"
    } else if combined.contains("displayport") {
        "displayport"
    } else if combined.contains("null") || combined.contains("rdpsink") || combined.contains("rdpsource") || combined.contains("virtual") || combined.contains("luna_capture_bus") {
        "virtual"
    } else if combined.contains("pci") || combined.contains("analog") || combined.contains("built-in") || combined.contains("speaker") {
        "built_in"
    } else {
        "unknown"
    }
}

fn classify_listening(transport: &str, name: &str, active_port: Option<&str>) -> &'static str {
    let combined = format!("{name} {}", active_port.unwrap_or("")).to_ascii_lowercase();
    if combined.contains("headphone") || combined.contains("headset") || combined.contains("earbud") || combined.contains("airpods") {
        "headphones"
    } else if combined.contains("speaker") {
        "speakers"
    } else {
        match transport {
            "bluetooth" => "headphones",
            "hdmi" | "displayport" => "speakers",
            _ => "unknown",
        }
    }
}

/// Manages a temporary PulseAudio `module-null-sink` (+ optional loopback) used to isolate
/// captured system audio from Luna's own TTS playback (Linux equivalent of SCK
/// `excludesCurrentProcessAudio = true`). When `with_loopback_to_default` is enabled, it
/// temporarily redirects the default sink to `luna_capture_bus_<pid>`, moves existing
/// third-party sink-inputs onto it, and restores everything cleanly on Drop.
pub struct IsolatedCaptureBus {
    #[allow(dead_code)]
    pub sink_name: String,
    pub monitor_source: String,
    pub real_sink: Option<String>,
    restored_default_sink: Option<String>,
    module_ids: Vec<String>,
    cleaned: AtomicBool,
}

fn list_third_party_sink_inputs(exclude_pid: u32) -> Vec<String> {
    let Ok(raw) = pactl_cmd(&["-f", "json", "list", "sink-inputs"]) else {
        return Vec::new();
    };
    let Ok(Value::Array(items)) = serde_json::from_str::<Value>(&raw) else {
        return Vec::new();
    };
    let self_pid = exclude_pid.to_string();
    items
        .into_iter()
        .filter_map(|item| {
            let driver = item.get("driver").and_then(Value::as_str).unwrap_or("");
            if driver.contains("module-loopback") {
                return None;
            }
            let props = item.get("properties");
            let pid = props
                .and_then(|p| p.get("application.process.id"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let app_name = props
                .and_then(|p| p.get("application.name"))
                .and_then(Value::as_str)
                .unwrap_or("");
            if pid == self_pid || app_name == "LunaTranslator" {
                return None;
            }
            item.get("index").and_then(Value::as_u64).map(|i| i.to_string())
        })
        .collect()
}

impl IsolatedCaptureBus {
    pub fn create(prefix: &str, with_loopback_to_default: bool) -> Result<Self, String> {
        let real_sink = pactl_info_default("Default Sink:");
        let sink_name = format!("{prefix}_{}", std::process::id());
        let null_mod = pactl_cmd(&[
            "load-module",
            "module-null-sink",
            &format!("sink_name={sink_name}"),
            &format!("sink_properties=device.description={sink_name}"),
        ])?;
        let mut module_ids = vec![null_mod.trim().to_string()];
        let mut restored_default_sink = None;

        if with_loopback_to_default {
            if let Some(ref target) = real_sink {
                if !target.starts_with("luna_capture_bus") && target != &sink_name {
                    if let Ok(loop_mod) = pactl_cmd(&[
                        "load-module",
                        "module-loopback",
                        &format!("source={sink_name}.monitor"),
                        &format!("sink={target}"),
                        "latency_msec=50",
                        "source_dont_move=true",
                        "sink_dont_move=true",
                    ]) {
                        module_ids.push(loop_mod.trim().to_string());
                        if pactl_cmd(&["set-default-sink", &sink_name]).is_ok() {
                            restored_default_sink = Some(target.clone());
                            for idx in list_third_party_sink_inputs(std::process::id()) {
                                let _ = pactl_cmd(&["move-sink-input", &idx, &sink_name]);
                            }
                        }
                    }
                }
            }
        }

        Ok(Self {
            monitor_source: format!("{sink_name}.monitor"),
            sink_name,
            real_sink,
            restored_default_sink,
            module_ids,
            cleaned: AtomicBool::new(false),
        })
    }

    pub fn cleanup(&self) {
        if self.cleaned.swap(true, Ordering::SeqCst) {
            return;
        }
        // Restore original default sink and active third-party streams BEFORE unloading modules.
        if let Some(ref orig) = self.restored_default_sink {
            let _ = pactl_cmd(&["set-default-sink", orig]);
            for idx in list_third_party_sink_inputs(std::process::id()) {
                let _ = pactl_cmd(&["move-sink-input", &idx, orig]);
            }
        }
        // Unload in reverse order (loopback before null-sink).
        for id in self.module_ids.iter().rev() {
            if !id.is_empty() {
                let _ = pactl_cmd(&["unload-module", id]);
            }
        }
    }
}

impl Drop for IsolatedCaptureBus {
    fn drop(&mut self) {
        self.cleanup();
    }
}

pub fn load_null_sink_for_test(name: &str) -> Result<String, String> {
    let out = pactl_cmd(&[
        "load-module",
        "module-null-sink",
        &format!("sink_name={name}"),
        &format!("sink_properties=device.description={name}"),
    ])?;
    Ok(out.trim().to_string())
}

pub fn unload_module(id: &str) {
    if !id.is_empty() {
        let _ = pactl_cmd(&["unload-module", id]);
    }
}
