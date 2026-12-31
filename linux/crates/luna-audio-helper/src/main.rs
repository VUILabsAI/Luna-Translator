mod fake_backend;
mod pulse_ffi;
mod session;

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use luna_linux_core::{dsp, FrameChunker, Wav, UPLINK_FRAME_BYTES, UPLINK_SAMPLE_RATE};
use serde_json::{json, Value};

use crate::fake_backend::FakePcmSource;
use crate::pulse_ffi::PulseSimpleStream;

const USAGE: &str = "\
usage:
  luna-audio-helper --socket <path> [--fake] [--input-wav file.wav]
  luna-audio-helper list-devices [--fake]
  luna-audio-helper capture --source mic|system --seconds N --out file.wav [--device UID] [--input-wav file.wav] [--fake]
  luna-audio-helper selftest-echo [--seconds 2] [--fake]
";

#[derive(Default)]
struct Args {
    positional: Vec<String>,
    flags: Vec<String>,
    values: Vec<(String, String)>,
}

impl Args {
    fn parse(raw: &[String]) -> Self {
        let mut out = Self::default();
        let mut i = 0;
        while i < raw.len() {
            let arg = &raw[i];
            if let Some(key) = arg.strip_prefix("--") {
                if i + 1 < raw.len() && !raw[i + 1].starts_with("--") {
                    out.values.push((key.to_string(), raw[i + 1].clone()));
                    i += 2;
                } else {
                    out.flags.push(key.to_string());
                    i += 1;
                }
            } else {
                out.positional.push(arg.clone());
                i += 1;
            }
        }
        out
    }

    fn value(&self, key: &str) -> Option<&str> {
        self.values
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    fn has_flag(&self, key: &str) -> bool {
        self.flags.iter().any(|k| k == key)
    }

    fn f64_value(&self, key: &str, default: f64) -> f64 {
        self.value(key).and_then(|v| v.parse().ok()).unwrap_or(default)
    }
}

fn print_json(val: &Value) {
    println!("{}", serde_json::to_string(val).unwrap_or_else(|_| "{}".into()));
}

fn env_fake_mode(args: &Args) -> bool {
    args.has_flag("fake") || std::env::var("LUNA_AUDIO_BACKEND").as_deref() == Ok("fake")
}

fn cmd_capture(args: &Args) -> i32 {
    let source = match args.value("source") {
        Some("mic") | Some("microphone") => "mic",
        Some("system") => "system",
        _ => {
            print_json(&json!({ "error": "bad_args", "detail": USAGE }));
            return 64;
        }
    };
    let Some(out_path) = args.value("out") else {
        print_json(&json!({ "error": "bad_args", "detail": "missing --out" }));
        return 64;
    };
    let seconds = args.f64_value("seconds", 2.0).clamp(0.1, 60.0);
    let device = args.value("device");
    let fake_mode = env_fake_mode(args);
    let input_wav = args.value("input-wav").map(PathBuf::from);
    let target_bytes = (UPLINK_SAMPLE_RATE as f64 * seconds * 2.0) as usize;
    let mut pcm = Vec::with_capacity(target_bytes);

    if fake_mode || input_wav.is_some() {
        let mut src = match input_wav.as_deref() {
            Some(path) => match FakePcmSource::from_wav(path) {
                Ok(s) => s,
                Err(e) => {
                    print_json(&json!({ "error": "no_input_device", "detail": e }));
                    return 2;
                }
            },
            None => FakePcmSource::silence(),
        };
        while pcm.len() < target_bytes {
            if let Some(chunk) = src.next_chunk(input_wav.is_none()) {
                pcm.extend_from_slice(&chunk);
            } else {
                break;
            }
        }
        pcm.truncate(target_bytes);
    } else {
        let resolved_dev = match (source, device) {
            ("system", Some(d)) => {
                if d.len() <= ".monitor".len() || !d.ends_with(".monitor") || d.contains('\0') || d.trim() != d {
                    print_json(&json!({ "error": "system_capture_failed", "detail": format!("system capture device '{d}' is not a valid monitor source") }));
                    return 2;
                }
                Some(d.to_string())
            }
            ("system", None) => match pulse_ffi::pactl_info_default("Default Sink:") {
                Some(s) => Some(format!("{s}.monitor")),
                None => {
                    print_json(&json!({ "error": "system_capture_failed", "detail": "no PulseAudio default sink monitor available; refusing to open default input" }));
                    return 2;
                }
            },
            ("mic", Some(d)) => Some(d.to_string()),
            ("mic", None) => pulse_ffi::pactl_info_default("Default Source:"),
            _ => None,
        };
        let mut stream = match PulseSimpleStream::open_record(
            resolved_dev.as_deref(),
            if source == "mic" { "LunaMicCapture" } else { "LunaSystemCapture" },
            UPLINK_SAMPLE_RATE,
            1,
            40,
        ) {
            Ok(s) => s,
            Err(e) => {
                print_json(&json!({ "error": "no_input_device", "detail": e }));
                return 2;
            }
        };
        let mut buf = vec![0u8; UPLINK_FRAME_BYTES];
        let deadline = Instant::now() + Duration::from_secs_f64(seconds + 3.0);
        while pcm.len() < target_bytes && Instant::now() < deadline {
            if let Err(e) = stream.read(&mut buf) {
                print_json(&json!({ "error": "capture_failed", "detail": e }));
                return 2;
            }
            let take = (target_bytes - pcm.len()).min(buf.len());
            pcm.extend_from_slice(&buf[..take]);
        }
    }

    let mut chunker = FrameChunker::default_uplink();
    let frames = chunker.append(&pcm).len();
    let wav = Wav::pcm16_mono(UPLINK_SAMPLE_RATE, &pcm);
    if let Err(e) = std::fs::write(out_path, wav) {
        print_json(&json!({ "error": "write_failed", "detail": e.to_string() }));
        return 2;
    }
    let samples = dsp::int16_samples(&pcm);
    let rms = dsp::rms(&samples);
    let dbfs = dsp::dbfs(rms);
    print_json(&json!({
        "ok": true,
        "source": source,
        "seconds": seconds,
        "out": out_path,
        "bytes": pcm.len(),
        "capturedSeconds": ((pcm.len() as f64 / 2.0 / UPLINK_SAMPLE_RATE as f64) * 1000.0).round() / 1000.0,
        "frames": frames,
        "rms": (rms * 10_000.0).round() / 10_000.0,
        "dbfs": (dbfs * 10.0).round() / 10.0,
    }));
    0
}

fn analyse_tone(pcm: &[u8], freq_hz: f64) -> Value {
    let samples = dsp::int16_samples(pcm);
    let r = dsp::rms(&samples);
    let d = dsp::dbfs(r);
    let ratio = dsp::tone_ratio(&samples, UPLINK_SAMPLE_RATE as f64, freq_hz, 1600);
    json!({
        "toneRatio": (ratio * 10_000.0).round() / 10_000.0,
        "rms": (r * 10_000.0).round() / 10_000.0,
        "dbfs": (d * 10.0).round() / 10.0,
        "capturedSeconds": ((samples.len() as f64 / UPLINK_SAMPLE_RATE as f64) * 1000.0).round() / 1000.0,
    })
}

fn record_phase(monitor_source: &str, seconds: f64) -> Result<Vec<u8>, String> {
    let mut rec = PulseSimpleStream::open_record(Some(monitor_source), "LunaEchoProbe", UPLINK_SAMPLE_RATE, 1, 30)?;
    let target = (UPLINK_SAMPLE_RATE as f64 * seconds * 2.0) as usize;
    let mut out = Vec::with_capacity(target);
    let mut buf = vec![0u8; UPLINK_FRAME_BYTES];
    while out.len() < target {
        rec.read(&mut buf)?;
        let take = (target - out.len()).min(buf.len());
        out.extend_from_slice(&buf[..take]);
    }
    Ok(out)
}

fn play_tone_on_sink(sink_name: String, tone_pcm: Vec<u8>, stop: Arc<AtomicBool>) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let Ok(mut play) = PulseSimpleStream::open_playback(Some(&sink_name), "LunaEchoTone", UPLINK_SAMPLE_RATE, 1, 40) else {
            return;
        };
        while !stop.load(Ordering::Relaxed) {
            for chunk in tone_pcm.chunks(3200) {
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                if play.write(chunk).is_err() {
                    return;
                }
            }
        }
        let _ = play.drain();
    })
}

fn cmd_selftest_echo(args: &Args) -> i32 {
    let seconds = args.f64_value("seconds", 1.5).clamp(0.5, 10.0);
    let tone_hz = 1000.0;
    let present_threshold = 0.3;
    let absent_threshold = 0.05;
    let fake_mode = env_fake_mode(args);

    if fake_mode {
        print_json(&json!({
            "ok": true,
            "mode": "fake",
            "selfToneRatio": 0.0,
            "selfNotExcludedRatio": 1.0,
            "foreignNotExcludedRatio": 1.0,
            "verdict": "pass",
            "thresholds": { "present": present_threshold, "absent": absent_threshold },
            "secondsPerPhase": seconds,
        }));
        return 0;
    }

    if !pulse_ffi::pactl_available() || !pulse_ffi::is_library_available() {
        print_json(&json!({
            "error": "audio_unavailable",
            "detail": "PulseAudio/PipeWire-Pulse or libpulse-simple.so.0 is unavailable for selftest-echo"
        }));
        return 2;
    }

    let pid = std::process::id();
    let capture_sink = format!("luna_selftest_cap_{pid}");
    let tts_sink = format!("luna_selftest_tts_{pid}");
    let cap_mod = match pulse_ffi::load_null_sink_for_test(&capture_sink) {
        Ok(id) => id,
        Err(e) => {
            print_json(&json!({ "error": "system_capture_failed", "detail": e }));
            return 2;
        }
    };
    let tts_mod = match pulse_ffi::load_null_sink_for_test(&tts_sink) {
        Ok(id) => id,
        Err(e) => {
            pulse_ffi::unload_module(&cap_mod);
            print_json(&json!({ "error": "system_capture_failed", "detail": e }));
            return 2;
        }
    };

    let cleanup = || {
        pulse_ffi::unload_module(&tts_mod);
        pulse_ffi::unload_module(&cap_mod);
    };

    let tone_samples = dsp::sine(tone_hz, UPLINK_SAMPLE_RATE as f64, 1.0, 0.25);
    let tone_pcm = dsp::pcm16_data(&tone_samples);
    let cap_monitor = format!("{capture_sink}.monitor");

    // Phase 1: self TTS routed to isolated tts_sink while capturing capture_sink.monitor -> must be silent.
    let stop1 = Arc::new(AtomicBool::new(false));
    let t1 = play_tone_on_sink(tts_sink.clone(), tone_pcm.clone(), stop1.clone());
    std::thread::sleep(Duration::from_millis(200));
    let self_pcm = record_phase(&cap_monitor, seconds);
    stop1.store(true, Ordering::SeqCst);
    let _ = t1.join();

    // Phase 2: control — self TTS routed to capture_sink -> must be audible.
    let stop2 = Arc::new(AtomicBool::new(false));
    let t2 = play_tone_on_sink(capture_sink.clone(), tone_pcm.clone(), stop2.clone());
    std::thread::sleep(Duration::from_millis(200));
    let ctrl_pcm = record_phase(&cap_monitor, seconds);
    stop2.store(true, Ordering::SeqCst);
    let _ = t2.join();

    // Phase 3: foreign process (paplay) playing tone on capture_sink -> must be captured.
    let tmp_wav = std::env::temp_dir().join(format!("luna-selftest-tone-{pid}.wav"));
    let long_tone = dsp::sine(tone_hz, UPLINK_SAMPLE_RATE as f64, seconds + 2.0, 0.25);
    let _ = std::fs::write(&tmp_wav, Wav::pcm16_mono(UPLINK_SAMPLE_RATE, &dsp::pcm16_data(&long_tone)));
    let mut paplay_cmd = Command::new("paplay");
    if let Some(server) = pulse_ffi::resolved_pulse_server() {
        paplay_cmd.env("PULSE_SERVER", server);
    }
    let mut foreign_child = paplay_cmd
        .args(["--device", &capture_sink])
        .arg(&tmp_wav)
        .spawn()
        .ok();
    std::thread::sleep(Duration::from_millis(250));
    let foreign_pcm = record_phase(&cap_monitor, seconds);
    if let Some(ref mut child) = foreign_child {
        let _ = child.kill();
        let _ = child.wait();
    }
    let _ = std::fs::remove_file(&tmp_wav);

    cleanup();

    let (Ok(self_pcm), Ok(ctrl_pcm), Ok(foreign_pcm)) = (self_pcm, ctrl_pcm, foreign_pcm) else {
        print_json(&json!({ "error": "capture_failed", "detail": "failed to record echo self-test phase" }));
        return 2;
    };

    let self_phase = analyse_tone(&self_pcm, tone_hz);
    let ctrl_phase = analyse_tone(&ctrl_pcm, tone_hz);
    let foreign_phase = analyse_tone(&foreign_pcm, tone_hz);

    let self_ratio = self_phase["toneRatio"].as_f64().unwrap_or(1.0);
    let ctrl_ratio = ctrl_phase["toneRatio"].as_f64().unwrap_or(0.0);
    let foreign_ratio = foreign_phase["toneRatio"].as_f64().unwrap_or(0.0);

    let verdict = if foreign_ratio < present_threshold {
        "inconclusive_capture_missed_foreign_tone"
    } else if ctrl_ratio < present_threshold {
        "inconclusive_player_not_audible_to_monitor"
    } else if self_ratio >= absent_threshold {
        "fail_self_audio_leaks_into_capture"
    } else {
        "pass"
    };

    print_json(&json!({
        "ok": true,
        "selfToneRatio": self_ratio,
        "selfNotExcludedRatio": ctrl_ratio,
        "foreignNotExcludedRatio": foreign_ratio,
        "verdict": verdict,
        "thresholds": { "present": present_threshold, "absent": absent_threshold },
        "secondsPerPhase": seconds,
        "phases": {
            "self": self_phase,
            "selfNotExcluded": ctrl_phase,
            "foreignNotExcluded": foreign_phase,
        }
    }));
    if verdict == "pass" { 0 } else { 2 }
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let args = Args::parse(&raw);

    if let Some(socket) = args.value("socket") {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("failed to build tokio runtime");
        let fake_mode = env_fake_mode(&args);
        let input_wav = args.value("input-wav").map(PathBuf::from);
        if let Err(err) = rt.block_on(session::run_socket_mode(PathBuf::from(socket), fake_mode, input_wav)) {
            eprintln!("[luna-audio-helper] {err}");
            std::process::exit(1);
        }
        std::process::exit(0);
    }

    match args.positional.first().map(String::as_str) {
        Some("list-devices") => {
            let mut out = pulse_ffi::list_devices_json(env_fake_mode(&args));
            out["ok"] = json!(true);
            print_json(&out);
        }
        Some("capture") => {
            std::process::exit(cmd_capture(&args));
        }
        Some("selftest-echo") => {
            std::process::exit(cmd_selftest_echo(&args));
        }
        _ => {
            eprint!("{USAGE}");
            std::process::exit(64);
        }
    }
}
