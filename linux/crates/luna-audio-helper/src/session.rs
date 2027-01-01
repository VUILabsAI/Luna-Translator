use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use luna_linux_core::{
    dsp, AudioOrigin, CaptureSource, ControlCommand, ControlParser, FrameChunker, IPCCodec,
    IPCFrameDecoder, IPCMessageType, DEFAULT_PLAYBACK_SAMPLE_RATE,
    HELPER_CAPABILITY_ECHO_CANCELLATION, UPLINK_FRAME_BYTES, UPLINK_SAMPLE_RATE,
};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::sync::mpsc;

use crate::fake_backend::FakePcmSource;
use crate::pulse_ffi::{self, IsolatedCaptureBus, PulseSimpleStream};

const PLAYBACK_RATE: u32 = 48_000;
const PLAYBACK_PIECE_BYTES: usize = PLAYBACK_RATE as usize / 50 * 2; // 20 ms

struct CaptureHandle {
    stop_flag: Arc<AtomicBool>,
    threads: Vec<std::thread::JoinHandle<()>>,
    _bus: Option<IsolatedCaptureBus>,
}

impl CaptureHandle {
    fn stop(self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        for t in self.threads {
            let _ = t.join();
        }
    }
}

enum PlaybackCmd {
    Configure { sample_rate: u32 },
    Pcm { data: Vec<u8>, gen: u64 },
    Clear { gen: u64 },
    SetOutput(Option<String>),
    Shutdown,
}

struct SharedPlaybackState {
    queued_bytes: AtomicU64,
    sample_rate: AtomicU32,
    volume_bits: AtomicU32,
    clear_gen: AtomicU64,
}

impl SharedPlaybackState {
    fn new() -> Self {
        Self {
            queued_bytes: AtomicU64::new(0),
            sample_rate: AtomicU32::new(DEFAULT_PLAYBACK_SAMPLE_RATE),
            volume_bits: AtomicU32::new(1.0f32.to_bits()),
            clear_gen: AtomicU64::new(0),
        }
    }

    fn queued_ms(&self) -> u64 {
        let bytes = self.queued_bytes.load(Ordering::Relaxed);
        let rate = self.sample_rate.load(Ordering::Relaxed).max(1) as u64;
        (bytes * 1000) / (rate * 2)
    }

    fn volume(&self) -> f32 {
        f32::from_bits(self.volume_bits.load(Ordering::Relaxed))
    }

    fn set_volume(&self, v: f32) {
        self.volume_bits.store(v.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }
}

/// Writes `pcm` in short pieces, each at the volume set by then: one chunk can hold a whole sentence,
/// and mute must not wait for its end.
fn write_at_volume(
    pcm: &[u8],
    shared: &SharedPlaybackState,
    mut write: impl FnMut(&[u8]) -> Result<(), String>,
) -> Result<(), String> {
    for piece in pcm.chunks(PLAYBACK_PIECE_BYTES) {
        let vol = shared.volume();
        let mut samples = dsp::int16_samples(piece);
        if (vol - 1.0).abs() > 1e-3 {
            for s in &mut samples {
                *s = ((*s as f32) * vol).round().clamp(-32768.0, 32767.0) as i16;
            }
        }
        write(&dsp::pcm16_data(&samples))?;
    }
    Ok(())
}

fn spawn_playback_thread(
    shared: Arc<SharedPlaybackState>,
    fake_mode: bool,
) -> (mpsc::UnboundedSender<PlaybackCmd>, std::thread::JoinHandle<()>) {
    let (tx, mut rx) = mpsc::unbounded_channel::<PlaybackCmd>();
    let handle = std::thread::spawn(move || {
        let mut out_device: Option<String> = None;
        let mut stream: Option<PulseSimpleStream> = None;
        let mut in_rate = DEFAULT_PLAYBACK_SAMPLE_RATE;
        let mut resampler = luna_linux_core::StreamingResampler::new(in_rate, PLAYBACK_RATE);
        let mut backlog: VecDeque<PlaybackCmd> = VecDeque::new();

        loop {
            let cmd = match backlog.pop_front() {
                Some(c) => c,
                None => match rx.blocking_recv() {
                    Some(c) => c,
                    None => break,
                },
            };
            match cmd {
                PlaybackCmd::Shutdown => break,
                PlaybackCmd::SetOutput(dev) => {
                    if out_device != dev {
                        out_device = dev;
                        stream = None; // reopen lazily on next chunk
                    }
                }
                PlaybackCmd::Configure { sample_rate } => {
                    in_rate = sample_rate;
                    shared.sample_rate.store(sample_rate, Ordering::Relaxed);
                    resampler = luna_linux_core::StreamingResampler::new(in_rate, PLAYBACK_RATE);
                }
                PlaybackCmd::Clear { gen } => {
                    // Only discard PCM chunks queued BEFORE `gen` (strict `<`); preserve chunks queued AFTER clearPlayback!
                    while let Ok(pending) = rx.try_recv() {
                        match pending {
                            PlaybackCmd::Pcm { data, gen: cgen } if cgen < gen => {
                                let cur = shared.queued_bytes.load(Ordering::Relaxed);
                                shared.queued_bytes.store(cur.saturating_sub(data.len() as u64), Ordering::Relaxed);
                            }
                            other => backlog.push_back(other),
                        }
                    }
                    if let Some(ref mut s) = stream {
                        let _ = s.flush();
                    }
                }
                PlaybackCmd::Pcm { data: pcm, gen } => {
                    let raw_len = pcm.len() as u64;
                    if gen < shared.clear_gen.load(Ordering::Relaxed) {
                        let cur = shared.queued_bytes.load(Ordering::Relaxed);
                        shared.queued_bytes.store(cur.saturating_sub(raw_len), Ordering::Relaxed);
                        continue;
                    }
                    let resampled = if in_rate == PLAYBACK_RATE {
                        pcm
                    } else {
                        resampler.process_pcm16le(&pcm)
                    };

                    if fake_mode || !pulse_ffi::is_library_available() {
                        let ms = (raw_len * 1000) / ((in_rate.max(1) as u64) * 2);
                        if ms > 0 {
                            std::thread::sleep(Duration::from_millis(ms.min(50)));
                        }
                    } else {
                        if stream.is_none() {
                            match PulseSimpleStream::open_playback(
                                out_device.as_deref(),
                                "LunaTTS",
                                PLAYBACK_RATE,
                                1,
                                60,
                            ) {
                                Ok(s) => stream = Some(s),
                                Err(err) => {
                                    eprintln!("[luna-audio-helper] playback open failed: {err}");
                                }
                            }
                        }
                        if let Some(ref mut s) = stream {
                            if let Err(err) = write_at_volume(&resampled, &shared, |piece| s.write(piece)) {
                                eprintln!("[luna-audio-helper] playback write failed: {err}");
                                stream = None;
                            }
                        }
                    }
                    let cur = shared.queued_bytes.load(Ordering::Relaxed);
                    shared.queued_bytes.store(cur.saturating_sub(raw_len), Ordering::Relaxed);
                }
            }
        }
    });
    (tx, handle)
}

fn spawn_capture_worker(
    origin: AudioOrigin,
    device: Option<String>,
    fake_mode: bool,
    input_wav: Option<PathBuf>,
    stop_flag: Arc<AtomicBool>,
    out_tx: mpsc::UnboundedSender<Vec<u8>>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut chunker = FrameChunker::default_uplink();
        let mut frame_counter: u64 = 0;

        let mut emit_pcm = |pcm16: &[u8]| {
            for frame in chunker.append(pcm16) {
                if let Ok(encoded) = IPCCodec::encode_audio(origin, &frame) {
                    let _ = out_tx.send(encoded);
                }
                frame_counter += 1;
                if frame_counter % 2 == 0 {
                    let samples = dsp::int16_samples(&frame);
                    let r = dsp::rms(&samples);
                    let d = dsp::dbfs(r);
                    let lvl = json!({
                        "event": "level",
                        "origin": origin.name(),
                        "rms": (r * 10_000.0).round() / 10_000.0,
                        "dbfs": (d * 10.0).round() / 10.0,
                    });
                    if let Ok(encoded) = IPCCodec::encode_control(&lvl) {
                        let _ = out_tx.send(encoded);
                    }
                }
            }
        };

        if fake_mode || input_wav.is_some() {
            let mut src = match input_wav.as_deref() {
                Some(path) => match FakePcmSource::from_wav(path) {
                    Ok(s) => s,
                    Err(e) => {
                        let err = json!({ "event": "error", "code": "no_input_device", "message": e, "captureLost": true });
                        if let Ok(encoded) = IPCCodec::encode_control(&err) {
                            let _ = out_tx.send(encoded);
                        }
                        return;
                    }
                },
                None => FakePcmSource::silence(),
            };
            let pace = src.chunk_duration();
            while !stop_flag.load(Ordering::Relaxed) {
                if let Some(chunk) = src.next_chunk(input_wav.is_none()) {
                    emit_pcm(&chunk);
                    std::thread::sleep(pace);
                } else {
                    break;
                }
            }
        } else {
            let mut stream = match PulseSimpleStream::open_record(
                device.as_deref(),
                if origin == AudioOrigin::Microphone { "LunaMic" } else { "LunaSystem" },
                UPLINK_SAMPLE_RATE,
                1,
                40,
            ) {
                Ok(s) => s,
                Err(e) => {
                    let err = json!({
                        "event": "error",
                        "code": if origin == AudioOrigin::Microphone { "no_input_device" } else { "system_capture_failed" },
                        "message": e,
                        "captureLost": true
                    });
                    if let Ok(encoded) = IPCCodec::encode_control(&err) {
                        let _ = out_tx.send(encoded);
                    }
                    return;
                }
            };
            let mut buf = vec![0u8; UPLINK_FRAME_BYTES];
            while !stop_flag.load(Ordering::Relaxed) {
                match stream.read(&mut buf) {
                    Ok(()) => emit_pcm(&buf),
                    Err(e) => {
                        let err = json!({
                            "event": "error",
                            "code": if origin == AudioOrigin::Microphone { "no_input_device" } else { "system_capture_failed" },
                            "message": e,
                            "captureLost": true
                        });
                        if let Ok(encoded) = IPCCodec::encode_control(&err) {
                            let _ = out_tx.send(encoded);
                        }
                        break;
                    }
                }
            }
        }

        if let Some(tail) = chunker.flush(true) {
            if let Ok(encoded) = IPCCodec::encode_audio(origin, &tail) {
                let _ = out_tx.send(encoded);
            }
        }
        // If capture ended naturally (e.g. --input-wav reached EOF), notify the client.
        if !stop_flag.load(Ordering::Relaxed) {
            let stopped = json!({
                "event": "stopped",
                "reason": "eof",
                "origin": origin.name(),
            });
            if let Ok(encoded) = IPCCodec::encode_control(&stopped) {
                let _ = out_tx.send(encoded);
            }
        }
    })
}

pub async fn run_socket_mode(
    socket_path: PathBuf,
    fake_mode: bool,
    input_wav: Option<PathBuf>,
) -> Result<(), String> {
    let stream = UnixStream::connect(&socket_path)
        .await
        .map_err(|e| format!("failed to connect to {}: {e}", socket_path.display()))?;
    let (mut reader, mut writer) = stream.into_split();

    let (out_tx, mut out_rx) = mpsc::unbounded_channel::<Vec<u8>>();
    let writer_task = tokio::spawn(async move {
        while let Some(bytes) = out_rx.recv().await {
            if writer.write_all(&bytes).await.is_err() {
                break;
            }
        }
    });

    let send_json = |tx: &mpsc::UnboundedSender<Vec<u8>>, val: Value| {
        if let Ok(frame) = IPCCodec::encode_control(&val) {
            let _ = tx.send(frame);
        }
    };

    let playback_state = Arc::new(SharedPlaybackState::new());
    let (playback_tx, playback_thread) = spawn_playback_thread(playback_state.clone(), fake_mode);
    let capture_slot: Arc<Mutex<Option<CaptureHandle>>> = Arc::new(Mutex::new(None));
    let active_aec = Arc::new(AtomicBool::new(false));
    let mut odd_playback_byte: Option<u8> = None;

    // Emit ready event once connected (PROTOCOL.md § Events).
    send_json(
        &out_tx,
        json!({
            "event": "ready",
            "version": "0.2.0",
            "pid": std::process::id(),
            "uplink": {
                "sampleRate": UPLINK_SAMPLE_RATE,
                "frameBytes": UPLINK_FRAME_BYTES,
            },
            "playbackSampleRate": DEFAULT_PLAYBACK_SAMPLE_RATE,
            "capabilities": [HELPER_CAPABILITY_ECHO_CANCELLATION],
            "audioBackend": if fake_mode { "fake" } else if pulse_ffi::is_library_available() { "pulse" } else { "unavailable" },
        }),
    );

    let mut decoder = IPCFrameDecoder::new();
    let mut read_buf = vec![0u8; 64 * 1024];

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
        let n = tokio::select! {
            _ = &mut shutdown => break,
            res = reader.read(&mut read_buf) => match res {
                Ok(0) => break,
                Ok(n) => n,
                Err(_) => break,
            }
        };

        let messages = match decoder.feed(&read_buf[..n]) {
            Ok(msgs) => msgs,
            Err(err) => {
                send_json(&out_tx, json!({ "event": "error", "code": "bad_frame", "message": err.to_string() }));
                break;
            }
        };

        for msg in messages {
            match IPCMessageType::from_u8(msg.msg_type) {
                Some(IPCMessageType::Playback) => {
                    let mut chunk = Vec::with_capacity(msg.payload.len() + 1);
                    if let Some(prev) = odd_playback_byte.take() {
                        chunk.push(prev);
                    }
                    chunk.extend_from_slice(&msg.payload);
                    if chunk.len() % 2 == 1 {
                        odd_playback_byte = chunk.pop();
                    }
                    if !chunk.is_empty() {
                        let gen = playback_state.clear_gen.load(Ordering::Relaxed);
                        playback_state.queued_bytes.fetch_add(chunk.len() as u64, Ordering::Relaxed);
                        let _ = playback_tx.send(PlaybackCmd::Pcm { data: chunk, gen });
                    }
                }
                Some(IPCMessageType::Control) => {
                    let req = match ControlParser::parse(&msg.payload) {
                        Ok(r) => r,
                        Err(e) => {
                            if let Some(id) = e.id {
                                send_json(&out_tx, json!({ "id": id, "ok": false, "code": e.code, "error": e.message }));
                            } else {
                                send_json(&out_tx, json!({ "event": "error", "code": e.code, "message": e.message }));
                            }
                            continue;
                        }
                    };
                    let reply_id = req.id;
                    let reply_ok = |result: Value| {
                        if let Some(ref id) = reply_id {
                            send_json(&out_tx, json!({ "id": id, "ok": true, "result": result }));
                        }
                    };
                    let reply_err = |code: &str, message: String| {
                        if let Some(ref id) = reply_id {
                            send_json(&out_tx, json!({ "id": id, "ok": false, "code": code, "error": message }));
                        } else {
                            send_json(&out_tx, json!({ "event": "error", "code": code, "message": message }));
                        }
                    };

                    match req.command {
                        ControlCommand::Ping => {
                            reply_ok(json!({
                                "pong": true,
                                "queuedMs": playback_state.queued_ms(),
                                "outputLost": Value::Null,
                                "echoCancellation": active_aec.load(Ordering::Relaxed),
                            }));
                        }
                        ControlCommand::ListDevices => {
                            let devices = pulse_ffi::list_devices_json(fake_mode);
                            if reply_id.is_some() {
                                reply_ok(devices);
                            } else {
                                let mut evt = devices;
                                evt["event"] = json!("devices");
                                send_json(&out_tx, evt);
                            }
                        }
                        ControlCommand::Play { sample_rate, volume } => {
                            if let Some(v) = volume {
                                playback_state.set_volume(v);
                            }
                            let _ = playback_tx.send(PlaybackCmd::Configure { sample_rate });
                            reply_ok(json!({ "sampleRate": sample_rate }));
                        }
                        ControlCommand::ClearPlayback => {
                            odd_playback_byte = None;
                            let gen = playback_state.clear_gen.fetch_add(1, Ordering::Relaxed) + 1;
                            let _ = playback_tx.send(PlaybackCmd::Clear { gen });
                            reply_ok(json!({}));
                        }
                        ControlCommand::SetOutput { device } => {
                            if let Some(ref dev) = device {
                                if !fake_mode && pulse_ffi::pactl_available() {
                                    let list = pulse_ffi::list_devices_json(false);
                                    let found = list
                                        .get("outputs")
                                        .and_then(Value::as_array)
                                        .is_some_and(|arr| arr.iter().any(|o| o.get("uid").and_then(Value::as_str) == Some(dev.as_str())));
                                    if !found {
                                        reply_err("device_not_found", format!("output device '{dev}' not found"));
                                        continue;
                                    }
                                }
                            }
                            let _ = playback_tx.send(PlaybackCmd::SetOutput(device));
                            reply_ok(json!({}));
                        }
                        ControlCommand::SetVolume(vol) => {
                            playback_state.set_volume(vol);
                            reply_ok(json!({ "volume": vol.clamp(0.0, 1.0) }));
                        }
                        ControlCommand::Stop => {
                            let prev = capture_slot.lock().unwrap().take();
                            if let Some(h) = prev {
                                h.stop();
                                send_json(&out_tx, json!({ "event": "stopped" }));
                            }
                            active_aec.store(false, Ordering::Relaxed);
                            reply_ok(json!({}));
                        }
                        ControlCommand::Start {
                            source,
                            input_device,
                            exclude_pids,
                            echo_cancellation,
                        } => {
                            if let Some(prev) = capture_slot.lock().unwrap().take() {
                                prev.stop();
                            }

                            // Validate input_wav BEFORE reporting `started` / `ok: true`.
                            if let Some(ref wav_path) = input_wav {
                                if let Err(e) = FakePcmSource::from_wav(wav_path) {
                                    reply_err("no_input_device", e);
                                    continue;
                                }
                            }

                            let wants_sys = matches!(source, CaptureSource::System | CaptureSource::Dual);
                            let wants_mic = matches!(source, CaptureSource::Mic | CaptureSource::Dual);
                            let mut bus: Option<IsolatedCaptureBus> = None;

                            // Fail closed: NEVER pass None to PulseAudio for system audio (would silently capture default mic!).
                            let sys_source_device = if wants_sys && !fake_mode && input_wav.is_none() {
                                if let Some(ref dev) = input_device {
                                    if source == CaptureSource::System {
                                        if dev.len() <= ".monitor".len()
                                            || !dev.ends_with(".monitor")
                                            || dev.contains('\0')
                                            || dev.trim() != dev.as_str()
                                        {
                                            reply_err("system_capture_failed", format!("system capture device '{dev}' is not a valid monitor source"));
                                            continue;
                                        }
                                        Some(dev.clone())
                                    } else {
                                        // dual mode uses input_device for mic and needs a verified monitor for system
                                        if !pulse_ffi::pactl_available() {
                                            reply_err("system_capture_failed", "pactl unavailable; refusing to open default input for system audio".to_string());
                                            continue;
                                        }
                                        match IsolatedCaptureBus::create("luna_capture_bus", true) {
                                            Ok(b) => {
                                                let mon = b.monitor_source.clone();
                                                if let Some(ref real) = b.real_sink {
                                                    let _ = playback_tx.send(PlaybackCmd::SetOutput(Some(real.clone())));
                                                }
                                                bus = Some(b);
                                                Some(mon)
                                            }
                                            Err(e) => {
                                                reply_err("system_capture_failed", format!("cannot create isolated system capture bus: {e}"));
                                                continue;
                                            }
                                        }
                                    }
                                } else {
                                    if !pulse_ffi::pactl_available() {
                                        reply_err("system_capture_failed", "pactl unavailable; refusing to open default input for system audio".to_string());
                                        continue;
                                    }
                                    match IsolatedCaptureBus::create("luna_capture_bus", true) {
                                        Ok(b) => {
                                            let mon = b.monitor_source.clone();
                                            if let Some(ref real) = b.real_sink {
                                                // Keep our own TTS strictly on the real hardware sink so it never leaks into monitor_source.
                                                let _ = playback_tx.send(PlaybackCmd::SetOutput(Some(real.clone())));
                                            }
                                            bus = Some(b);
                                            Some(mon)
                                        }
                                        Err(_) => match pulse_ffi::pactl_info_default("Default Sink:") {
                                            Some(s) => Some(format!("{s}.monitor")),
                                            None => {
                                                reply_err("system_capture_failed", "no default PulseAudio sink found for system audio monitor".to_string());
                                                continue;
                                            }
                                        },
                                    }
                                }
                            } else {
                                input_device.clone()
                            };

                            let stop_flag = Arc::new(AtomicBool::new(false));
                            let mut threads = Vec::new();
                            if wants_sys {
                                threads.push(spawn_capture_worker(
                                    AudioOrigin::System,
                                    sys_source_device,
                                    fake_mode,
                                    input_wav.clone(),
                                    stop_flag.clone(),
                                    out_tx.clone(),
                                ));
                            }
                            if wants_mic {
                                threads.push(spawn_capture_worker(
                                    AudioOrigin::Microphone,
                                    input_device.clone(),
                                    fake_mode,
                                    input_wav.clone(),
                                    stop_flag.clone(),
                                    out_tx.clone(),
                                ));
                            }
                            // True hardware AEC is not yet implemented on Linux; keep ping/started consistent.
                            active_aec.store(false, Ordering::Relaxed);
                            *capture_slot.lock().unwrap() = Some(CaptureHandle {
                                stop_flag,
                                threads,
                                _bus: bus,
                            });

                            let mut started = json!({
                                "event": "started",
                                "source": source.as_str(),
                                "sampleRate": UPLINK_SAMPLE_RATE,
                                "frameBytes": UPLINK_FRAME_BYTES,
                            });
                            if wants_mic {
                                started["inputDevice"] = input_device.clone().map(Value::String).unwrap_or(Value::Null);
                                started["inputDeviceFallback"] = json!(false);
                                started["echoCancellation"] = json!(false);
                                if echo_cancellation {
                                    started["echoCancellationError"] = json!("aec_unavailable");
                                }
                            }
                            if wants_sys {
                                started["excludedPids"] = json!(exclude_pids);
                                started["unlistedPids"] = json!([]);
                            }
                            send_json(&out_tx, started.clone());
                            reply_ok(started);
                        }
                        ControlCommand::IslandUpdate(_)
                        | ControlCommand::IslandConfig(_)
                        | ControlCommand::IslandExitFullscreen { .. } => {
                            // Headless audio helper delegates UI overlays to luna-community-gtk.
                            reply_ok(json!({ "visible": false }));
                        }
                    }
                }
                _ => {
                    send_json(&out_tx, json!({ "event": "error", "code": "bad_frame", "message": "unexpected frame type" }));
                }
            }
        }
    }

    if let Some(prev) = capture_slot.lock().unwrap().take() {
        prev.stop();
    }
    let _ = playback_tx.send(PlaybackCmd::Shutdown);
    let _ = playback_thread.join();
    drop(out_tx);
    let _ = writer_task.await;
    Ok(())
}

#[allow(dead_code)]
fn _err_helper(code: &str, message: &str) -> Value {
    json!({ "error": code, "detail": message })
}
