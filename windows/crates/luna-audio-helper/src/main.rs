mod fake_backend;
mod session;
mod wasapi_ffi;

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use luna_win_core::{dsp, FrameChunker, Wav, UPLINK_FRAME_BYTES, UPLINK_SAMPLE_RATE};
use serde_json::{json, Value};

use crate::fake_backend::FakePcmSource;
use crate::wasapi_ffi::WasapiPlayer;

const USAGE: &str = "\
usage:
  luna-audio-helper --pipe <\\\\.\\pipe\\name> [--fake] [--input-wav file.wav]
  luna-audio-helper list-devices [--fake]
  luna-audio-helper capture --source mic|system --seconds N --out file.wav [--device UID] [--input-wav file.wav] [--fake]
  luna-audio-helper selftest-echo [--seconds 1.6] [--fake]
";

#[derive(Default)]
struct Args {
    positional: Vec<String>,
    flags: Vec<String>,
    values: Vec<(String, String)>,
}

impl Args {
    fn parse(raw: &[String]) -> Result<Self, String> {
        let mut out = Self::default();
        let value_flags = [
            "pipe", "socket", "source", "seconds", "out", "device", "input-wav", "hz", "amplitude",
        ];
        let mut i = 0;
        while i < raw.len() {
            let arg = &raw[i];
            if let Some(key) = arg.strip_prefix("--") {
                if value_flags.contains(&key) {
                    let Some(val) = raw.get(i + 1) else {
                        return Err(format!("missing value for --{key}"));
                    };
                    out.values.push((key.to_string(), val.clone()));
                    i += 2;
                } else if matches!(key, "fake" | "no-self-tone" | "help") {
                    out.flags.push(key.to_string());
                    i += 1;
                } else {
                    return Err(format!("unknown flag --{key}"));
                }
            } else {
                out.positional.push(arg.clone());
                i += 1;
            }
        }
        Ok(out)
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

fn generate_sine_pcm16le(sample_rate: u32, freq_hz: f64, seconds: f64, amplitude: f64) -> Vec<u8> {
    let total = (sample_rate as f64 * seconds) as usize;
    let mut samples = Vec::with_capacity(total);
    for i in 0..total {
        let t = (i as f64) / (sample_rate as f64);
        let v = (2.0 * std::f64::consts::PI * freq_hz * t).sin() * amplitude * 32767.0;
        samples.push(v.round().clamp(-32768.0, 32767.0) as i16);
    }
    dsp::pcm16_data(&samples)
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
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_timer = stop_flag.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs_f64(seconds + 0.15));
            stop_timer.store(true, Ordering::SeqCst);
        });
        let collected = std::cell::RefCell::new(&mut pcm);
        let res = if source == "system" {
            wasapi_ffi::capture_system_isolated_loop(std::process::id(), stop_flag.clone(), None, |chunk| {
                let mut buf = collected.borrow_mut();
                if buf.len() < target_bytes {
                    let take = (target_bytes - buf.len()).min(chunk.len());
                    buf.extend_from_slice(&chunk[..take]);
                }
                if buf.len() >= target_bytes {
                    stop_flag.store(true, Ordering::SeqCst);
                }
            })
        } else {
            wasapi_ffi::capture_mic_loop(device, stop_flag.clone(), None, |chunk| {
                let mut buf = collected.borrow_mut();
                if buf.len() < target_bytes {
                    let take = (target_bytes - buf.len()).min(chunk.len());
                    buf.extend_from_slice(&chunk[..take]);
                }
                if buf.len() >= target_bytes {
                    stop_flag.store(true, Ordering::SeqCst);
                }
            })
            .map(|_| ())
        };
        if let Err(e) = res {
            print_json(&json!({
                "error": if source == "mic" { "no_input_device" } else { "system_capture_failed" },
                "detail": e
            }));
            return 2;
        }
    }

    let wav_bytes = Wav::pcm16_mono(UPLINK_SAMPLE_RATE, &pcm);
    if let Err(e) = std::fs::write(out_path, &wav_bytes) {
        print_json(&json!({ "error": "io_error", "detail": e.to_string() }));
        return 1;
    }
    let mut chunker = FrameChunker::default_uplink();
    let mut frames = chunker.append(&pcm).len();
    if chunker.flush(true).is_some() {
        frames += 1;
    }
    print_json(&json!({
        "ok": true,
        "source": source,
        "out": out_path,
        "sampleRate": UPLINK_SAMPLE_RATE,
        "pcmBytes": pcm.len(),
        "frames": frames,
        "frameBytes": UPLINK_FRAME_BYTES,
    }));
    0
}

fn cmd_play_tone(args: &Args) -> i32 {
    let hz = args.f64_value("hz", 1000.0).clamp(50.0, 12000.0);
    let seconds = args.f64_value("seconds", 1.5).clamp(0.1, 10.0);
    let amp = args.f64_value("amplitude", 0.35).clamp(0.01, 0.9);
    let pcm = generate_sine_pcm16le(48_000, hz, seconds, amp);
    let mut player = match WasapiPlayer::open(None, 48_000) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("play-tone open failed: {e}");
            return 2;
        }
    };
    if let Err(e) = player.write_pcm16le(&pcm) {
        eprintln!("play-tone write failed: {e}");
        return 2;
    }
    player.drain();
    0
}

fn cmd_internal_self_capture(args: &Args) -> i32 {
    let seconds = args.f64_value("seconds", 1.6).clamp(0.3, 10.0);
    let Some(out_path) = args.value("out") else {
        print_json(&json!({ "error": "bad_args", "detail": "missing --out" }));
        return 64;
    };
    let play_self = !args.has_flag("no-self-tone");
    let stop_flag = Arc::new(AtomicBool::new(false));
    let play_stop = stop_flag.clone();
    let self_tone_ok = Arc::new(AtomicBool::new(!play_self));
    let tone_ok_flag = self_tone_ok.clone();
    let self_thread = if play_self {
        Some(std::thread::spawn(move || {
            if let Ok(mut player) = WasapiPlayer::open(None, 48_000) {
                let tone = generate_sine_pcm16le(48_000, 440.0, seconds + 0.5, 0.45);
                let chunk_bytes = 48_00 * 2; // 50ms chunks
                let mut wrote_any = false;
                for chunk in tone.chunks(chunk_bytes) {
                    if play_stop.load(Ordering::Relaxed) {
                        break;
                    }
                    if player.write_pcm16le(chunk).is_err() {
                        break;
                    }
                    wrote_any = true;
                }
                if wrote_any {
                    tone_ok_flag.store(true, Ordering::SeqCst);
                }
            }
        }))
    } else {
        None
    };

    let target_bytes = (UPLINK_SAMPLE_RATE as f64 * seconds * 2.0) as usize;
    let mut pcm = Vec::with_capacity(target_bytes);
    let cap_stop = stop_flag.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs_f64(seconds + 0.8));
        cap_stop.store(true, Ordering::SeqCst);
    });
    let res = wasapi_ffi::capture_system_isolated_loop(std::process::id(), stop_flag.clone(), None, |chunk| {
        if pcm.len() < target_bytes {
            let take = (target_bytes - pcm.len()).min(chunk.len());
            pcm.extend_from_slice(&chunk[..take]);
        }
        if pcm.len() >= target_bytes {
            stop_flag.store(true, Ordering::SeqCst);
        }
    });
    stop_flag.store(true, Ordering::SeqCst);
    if let Some(t) = self_thread {
        let _ = t.join();
    }
    if play_self && !self_tone_ok.load(Ordering::SeqCst) {
        print_json(&json!({ "error": "self_tone_failed", "detail": "failed to play 440 Hz self tone during echo test" }));
        return 2;
    }
    if let Err(e) = res {
        print_json(&json!({ "error": "system_capture_failed", "detail": e }));
        return 2;
    }
    let wav_bytes = Wav::pcm16_mono(UPLINK_SAMPLE_RATE, &pcm);
    if let Err(e) = std::fs::write(out_path, &wav_bytes) {
        print_json(&json!({ "error": "io_error", "detail": e.to_string() }));
        return 1;
    }
    0
}

fn read_wav_samples(path: &std::path::Path) -> Result<Vec<i16>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let (_sr, pcm) = Wav::parse_pcm16_mono(&bytes)
        .ok_or_else(|| format!("invalid PCM16 WAV {}", path.display()))?;
    Ok(dsp::int16_samples(&pcm))
}

fn cmd_selftest_echo(args: &Args) -> i32 {
    let seconds = args.f64_value("seconds", 1.6).clamp(0.6, 8.0);
    let fake_mode = env_fake_mode(args);
    if fake_mode {
        print_json(&json!({
            "pass": true,
            "mode": "fake",
            "selfLeakRatio": 0.0,
            "controlToneRatio": 1.0,
            "concurrentForeignRatio": 1.0,
        }));
        return 0;
    }

    if !wasapi_ffi::has_render_endpoint() {
        print_json(&json!({
            "pass": false,
            "error": "no_output_device",
            "detail": "no active Windows audio output endpoint available for selftest-echo",
        }));
        return 2;
    }

    let Ok(exe) = std::env::current_exe() else {
        print_json(&json!({ "pass": false, "error": "exe_path_failed" }));
        return 1;
    };
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let ctrl_wav = std::env::temp_dir().join(format!("luna-selftest-ctrl-{stamp}.wav"));
    let self_wav = std::env::temp_dir().join(format!("luna-selftest-self-{stamp}.wav"));

    // Control phase: sibling plays 1000 Hz; sibling capture excludes only itself (no self-tone).
    let mut ctrl_tone = match Command::new(&exe)
        .args(["play-tone", "--hz", "1000", "--seconds", &format!("{:.2}", seconds + 0.8), "--amplitude", "0.4"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            print_json(&json!({ "pass": false, "error": "spawn_failed", "detail": e.to_string() }));
            return 1;
        }
    };
    std::thread::sleep(Duration::from_millis(250));
    let ctrl_cap = Command::new(&exe)
        .args([
            "internal-self-capture",
            "--no-self-tone",
            "--seconds",
            &format!("{:.2}", seconds * 0.6),
            "--out",
            ctrl_wav.to_str().unwrap_or(""),
        ])
        .status();
    let _ = ctrl_tone.kill();
    let _ = ctrl_tone.wait();

    // Concurrent phase: sibling A plays 1000 Hz (outside B's process tree!); sibling B plays 440 Hz and captures excluding B.
    let mut foreign_tone = match Command::new(&exe)
        .args(["play-tone", "--hz", "1000", "--seconds", &format!("{:.2}", seconds + 1.0), "--amplitude", "0.4"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            let _ = std::fs::remove_file(&ctrl_wav);
            print_json(&json!({ "pass": false, "error": "spawn_failed", "detail": e.to_string() }));
            return 1;
        }
    };
    std::thread::sleep(Duration::from_millis(250));
    let self_cap = Command::new(&exe)
        .args([
            "internal-self-capture",
            "--seconds",
            &format!("{:.2}", seconds),
            "--out",
            self_wav.to_str().unwrap_or(""),
        ])
        .status();
    let _ = foreign_tone.kill();
    let _ = foreign_tone.wait();

    let ctrl_samples = read_wav_samples(&ctrl_wav).unwrap_or_default();
    let self_samples = read_wav_samples(&self_wav).unwrap_or_default();
    let _ = std::fs::remove_file(&ctrl_wav);
    let _ = std::fs::remove_file(&self_wav);

    let start = Instant::now();
    let _ = start;
    // Skip first 200ms transient if available.
    let trim = (UPLINK_SAMPLE_RATE as usize) / 5;
    let ctrl_slice = if ctrl_samples.len() > trim * 2 { &ctrl_samples[trim..] } else { &ctrl_samples[..] };
    let self_slice = if self_samples.len() > trim * 2 { &self_samples[trim..] } else { &self_samples[..] };

    let ctrl_1k = dsp::tone_ratio(ctrl_slice, UPLINK_SAMPLE_RATE as f64, 1000.0, 256);
    let self_440 = dsp::tone_ratio(self_slice, UPLINK_SAMPLE_RATE as f64, 440.0, 256);
    let foreign_1k = dsp::tone_ratio(self_slice, UPLINK_SAMPLE_RATE as f64, 1000.0, 256);
    let ok = ctrl_cap.is_ok_and(|s| s.success())
        && self_cap.is_ok_and(|s| s.success())
        && ctrl_1k > 0.40
        && self_440 < 0.05
        && foreign_1k > 0.40;

    print_json(&json!({
        "pass": ok,
        "mode": "wasapi-process-loopback",
        "selfLeakRatio": (self_440 * 10_000.0).round() / 10_000.0,
        "controlToneRatio": (ctrl_1k * 10_000.0).round() / 10_000.0,
        "concurrentForeignRatio": (foreign_1k * 10_000.0).round() / 10_000.0,
        "ctrlSamples": ctrl_slice.len(),
        "selfSamples": self_slice.len(),
    }));
    if ok { 0 } else { 1 }
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let args = match Args::parse(&raw) {
        Ok(a) => a,
        Err(e) => {
            print_json(&json!({ "error": "bad_args", "detail": e }));
            std::process::exit(64);
        }
    };
    if args.has_flag("help") {
        eprint!("{USAGE}");
        return;
    }

    if let Some(pipe) = args.value("pipe").or_else(|| args.value("socket")) {
        let fake_mode = env_fake_mode(&args);
        let input_wav = args.value("input-wav").map(PathBuf::from);
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");
        let res = rt.block_on(session::run_pipe_mode(pipe.to_string(), fake_mode, input_wav));
        if let Err(e) = res {
            eprintln!("[luna-audio-helper] {e}");
            std::process::exit(1);
        }
        return;
    }

    match args.positional.first().map(String::as_str) {
        Some("list-devices") => {
            print_json(&wasapi_ffi::list_devices_json(env_fake_mode(&args)));
        }
        Some("capture") => {
            std::process::exit(cmd_capture(&args));
        }
        Some("selftest-echo") => {
            std::process::exit(cmd_selftest_echo(&args));
        }
        Some("play-tone") => {
            std::process::exit(cmd_play_tone(&args));
        }
        Some("internal-self-capture") => {
            std::process::exit(cmd_internal_self_capture(&args));
        }
        _ => {
            eprint!("{USAGE}");
            std::process::exit(64);
        }
    }
}
