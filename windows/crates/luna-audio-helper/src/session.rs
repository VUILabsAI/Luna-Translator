use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{mpsc as std_mpsc, Arc, Mutex};
use std::time::Duration;

use luna_win_core::{
    dsp, AudioOrigin, CaptureSource, ControlCommand, ControlParser, FrameChunker, IPCCodec,
    IPCFrameDecoder, IPCMessageType, DEFAULT_PLAYBACK_SAMPLE_RATE, UPLINK_FRAME_BYTES,
    UPLINK_SAMPLE_RATE,
};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::mpsc;

use crate::fake_backend::FakePcmSource;
use crate::wasapi_ffi::{self, WasapiPlayer};

const MAX_PLAYBACK_QUEUE_BYTES: u64 = 48_000 * 2 * 10; // cap 10 seconds at 48 kHz mono
const PLAYBACK_PIECE_BYTES: usize = 24_000 / 50 * 2; // 20 ms at 24 kHz mono

struct CaptureHandle {
    stop_flag: Arc<AtomicBool>,
    threads: Vec<std::thread::JoinHandle<()>>,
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
    Clear { gen: u64, ack: std_mpsc::SyncSender<()> },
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

    fn sub_queued(&self, bytes: u64) {
        let mut cur = self.queued_bytes.load(Ordering::Relaxed);
        loop {
            let next = cur.saturating_sub(bytes);
            match self.queued_bytes.compare_exchange_weak(cur, next, Ordering::Relaxed, Ordering::Relaxed) {
                Ok(_) => break,
                Err(v) => cur = v,
            }
        }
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
        let mut player: Option<WasapiPlayer> = None;
        let mut in_rate = DEFAULT_PLAYBACK_SAMPLE_RATE;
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
                        player = None;
                    }
                }
                PlaybackCmd::Configure { sample_rate } => {
                    in_rate = sample_rate;
                    if let Some(ref mut p) = player {
                        p.set_input_rate(in_rate);
                    }
                    shared.sample_rate.store(sample_rate, Ordering::Relaxed);
                }
                PlaybackCmd::Clear { gen, ack } => {
                    // Drain BOTH `backlog` and `rx` for chunks queued strictly BEFORE `gen` (`cgen < gen`).
                    let mut kept = VecDeque::new();
                    while let Some(item) = backlog.pop_front() {
                        match item {
                            PlaybackCmd::Pcm { data, gen: cgen } if cgen < gen => {
                                shared.sub_queued(data.len() as u64);
                            }
                            other => kept.push_back(other),
                        }
                    }
                    backlog = kept;
                    while let Ok(pending) = rx.try_recv() {
                        match pending {
                            PlaybackCmd::Pcm { data, gen: cgen } if cgen < gen => {
                                shared.sub_queued(data.len() as u64);
                            }
                            other => backlog.push_back(other),
                        }
                    }
                    if let Some(ref mut p) = player {
                        p.flush();
                    }
                    let _ = ack.send(());
                }
                PlaybackCmd::Pcm { data: pcm, gen } => {
                    let raw_len = pcm.len() as u64;
                    if gen < shared.clear_gen.load(Ordering::Relaxed) {
                        shared.sub_queued(raw_len);
                        continue;
                    }
                    if fake_mode || !wasapi_ffi::has_render_endpoint() {
                        let ms = (raw_len * 1000) / ((in_rate.max(1) as u64) * 2);
                        let mut slept = 0u64;
                        while slept < ms.min(50) && gen >= shared.clear_gen.load(Ordering::Relaxed) {
                            let step = (ms.min(50) - slept).min(10);
                            std::thread::sleep(Duration::from_millis(step));
                            slept += step;
                        }
                    } else {
                        if player.is_none() {
                            match WasapiPlayer::open(out_device.as_deref(), in_rate) {
                                Ok(p) => player = Some(p),
                                Err(err) => {
                                    eprintln!("[luna-audio-helper] playback open failed: {err}");
                                }
                            }
                        }
                        if let Some(ref mut p) = player {
                            let written = write_at_volume(&pcm, &shared, |piece| {
                                p.write_pcm16le_checked(piece, &shared.clear_gen, gen)
                            });
                            if let Err(err) = written {
                                eprintln!("[luna-audio-helper] playback write failed: {err}");
                                player = None;
                            }
                        }
                    }
                    shared.sub_queued(raw_len);
                }
            }
        }
    });
    (tx, handle)
}

enum WorkerInit {
    Ready { device: Option<String>, fallback: bool },
    Err(String),
}

fn spawn_capture_worker(
    origin: AudioOrigin,
    device: Option<String>,
    fake_mode: bool,
    input_wav: Option<PathBuf>,
    stop_flag: Arc<AtomicBool>,
    remaining_workers: Arc<AtomicUsize>,
    out_tx: mpsc::UnboundedSender<Vec<u8>>,
    init_tx: std_mpsc::SyncSender<WorkerInit>,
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

        let mut init_failed = false;
        if fake_mode || input_wav.is_some() {
            let mut src = match input_wav.as_deref() {
                Some(path) => match FakePcmSource::from_wav(path) {
                    Ok(s) => s,
                    Err(e) => {
                        let _ = init_tx.send(WorkerInit::Err(e.clone()));
                        init_failed = true;
                        let err = json!({ "event": "error", "code": "no_input_device", "message": e, "captureLost": true });
                        if let Ok(encoded) = IPCCodec::encode_control(&err) {
                            let _ = out_tx.send(encoded);
                        }
                        if remaining_workers.fetch_sub(1, Ordering::SeqCst) == 1 && !stop_flag.load(Ordering::Relaxed) && !init_failed {
                            if let Ok(encoded) = IPCCodec::encode_control(&json!({ "event": "stopped", "reason": "eof" })) {
                                let _ = out_tx.send(encoded);
                            }
                        }
                        return;
                    }
                },
                None => FakePcmSource::silence(),
            };
            let _ = init_tx.send(WorkerInit::Ready { device: device.clone(), fallback: false });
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
            let res = if origin == AudioOrigin::System {
                let (sys_tx, sys_rx) = std_mpsc::sync_channel(1);
                let init_forward = init_tx.clone();
                std::thread::spawn(move || {
                    if let Ok(r) = sys_rx.recv() {
                        let _ = init_forward.send(match r {
                            Ok(()) => WorkerInit::Ready { device: None, fallback: false },
                            Err(e) => WorkerInit::Err(e),
                        });
                    }
                });
                wasapi_ffi::capture_system_isolated_loop(
                    std::process::id(),
                    stop_flag.clone(),
                    Some(sys_tx),
                    |pcm| emit_pcm(pcm),
                )
            } else {
                let (mic_tx, mic_rx) = std_mpsc::sync_channel(1);
                let init_forward = init_tx.clone();
                std::thread::spawn(move || {
                    if let Ok(r) = mic_rx.recv() {
                        let _ = init_forward.send(match r {
                            Ok((id, fb)) => WorkerInit::Ready { device: Some(id), fallback: fb },
                            Err(e) => WorkerInit::Err(e),
                        });
                    }
                });
                wasapi_ffi::capture_mic_loop(
                    device.as_deref(),
                    stop_flag.clone(),
                    Some(mic_tx),
                    |pcm| emit_pcm(pcm),
                )
                .map(|_| ())
            };
            if let Err(e) = res {
                init_failed = true;
                let err = json!({
                    "event": "error",
                    "code": if origin == AudioOrigin::Microphone { "no_input_device" } else { "system_capture_failed" },
                    "message": e,
                    "captureLost": true
                });
                if let Ok(encoded) = IPCCodec::encode_control(&err) {
                    let _ = out_tx.send(encoded);
                }
            }
        }

        if !init_failed {
            if let Some(tail) = chunker.flush(true) {
                if let Ok(encoded) = IPCCodec::encode_audio(origin, &tail) {
                    let _ = out_tx.send(encoded);
                }
            }
        }
        // Only the last worker emits a single aggregate EOF `stopped` event (if not cancelled via `stop`).
        if remaining_workers.fetch_sub(1, Ordering::SeqCst) == 1 && !stop_flag.load(Ordering::Relaxed) && !init_failed {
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

#[cfg(windows)]
async fn connect_pipe(pipe_name: &str) -> Result<tokio::net::windows::named_pipe::NamedPipeClient, String> {
    use tokio::net::windows::named_pipe::ClientOptions;
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    loop {
        match ClientOptions::new().open(pipe_name) {
            Ok(client) => return Ok(client),
            Err(e) if matches!(e.raw_os_error(), Some(231) | Some(2)) && std::time::Instant::now() < deadline => {
                tokio::time::sleep(Duration::from_millis(25)).await;
            }
            Err(e) => return Err(format!("failed to connect to pipe {pipe_name}: {e}")),
        }
    }
}

pub async fn run_pipe_mode(
    pipe_name: String,
    fake_mode: bool,
    input_wav: Option<PathBuf>,
) -> Result<(), String> {
    let validated = luna_win_core::validate_pipe_name(&pipe_name)?;
    #[cfg(not(windows))]
    {
        let _ = (validated, fake_mode, input_wav);
        return Err("Named Pipe mode is only available on Windows".into());
    }
    #[cfg(windows)]
    {
        let client = connect_pipe(&validated).await?;
        let (mut reader, mut writer) = tokio::io::split(client);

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
        let mut odd_playback_byte: Option<u8> = None;
        let mut current_play_rate: u32 = DEFAULT_PLAYBACK_SAMPLE_RATE;

        // Do NOT advertise `echoCancellation` capability since hardware AEC is not yet implemented.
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
                "capabilities": [],
                "audioBackend": if fake_mode { "fake" } else if wasapi_ffi::has_render_endpoint() { "wasapi" } else { "unavailable" },
            }),
        );

        let mut decoder = IPCFrameDecoder::new();
        let mut read_buf = vec![0u8; 64 * 1024];

        loop {
            let n = tokio::select! {
                _ = tokio::signal::ctrl_c() => break,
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
                            let cur_q = playback_state.queued_bytes.load(Ordering::Relaxed);
                            if cur_q.saturating_add(chunk.len() as u64) > MAX_PLAYBACK_QUEUE_BYTES {
                                send_json(&out_tx, json!({ "event": "error", "code": "playback_overflow", "message": "playback queue exceeded 10s limit" }));
                                continue;
                            }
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
                                    "echoCancellation": false,
                                }));
                            }
                            ControlCommand::ListDevices => {
                                let devices = wasapi_ffi::list_devices_json(fake_mode);
                                if reply_id.is_some() {
                                    reply_ok(devices);
                                } else {
                                    let mut evt = devices;
                                    evt["event"] = json!("devices");
                                    send_json(&out_tx, evt);
                                }
                            }
                            ControlCommand::Play { sample_rate, volume } => {
                                if current_play_rate != sample_rate {
                                    odd_playback_byte = None;
                                    current_play_rate = sample_rate;
                                }
                                if let Some(v) = volume {
                                    playback_state.set_volume(v);
                                }
                                let _ = playback_tx.send(PlaybackCmd::Configure { sample_rate });
                                reply_ok(json!({ "sampleRate": sample_rate }));
                            }
                            ControlCommand::ClearPlayback => {
                                odd_playback_byte = None;
                                let gen = playback_state.clear_gen.fetch_add(1, Ordering::Relaxed) + 1;
                                let (ack_tx, ack_rx) = std_mpsc::sync_channel(1);
                                let _ = playback_tx.send(PlaybackCmd::Clear { gen, ack: ack_tx });
                                // Wait (bounded) until playback thread finishes draining pre-`gen` chunks
                                // so `ping` immediately after `clearPlayback` reports accurate `queuedMs`.
                                let _ = tokio::task::spawn_blocking(move || {
                                    let _ = ack_rx.recv_timeout(Duration::from_millis(500));
                                })
                                .await;
                                reply_ok(json!({ "queuedMs": playback_state.queued_ms() }));
                            }
                            ControlCommand::SetOutput { device } => {
                                if let Some(ref dev) = device {
                                    if !fake_mode {
                                        let list = wasapi_ffi::list_devices_json(false);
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

                                let wants_sys = matches!(source, CaptureSource::System | CaptureSource::Dual);
                                let wants_mic = matches!(source, CaptureSource::Mic | CaptureSource::Dual);

                                // Refuse foreign exclude_pids honestly rather than falsely reporting excludedPids.
                                let self_pid = std::process::id() as i32;
                                if wants_sys && exclude_pids.iter().any(|&p| p != self_pid) {
                                    reply_err(
                                        "unsupported",
                                        "Windows process-loopback only excludes the helper process tree itself".into(),
                                    );
                                    continue;
                                }

                                if let Some(ref wav_path) = input_wav {
                                    if let Err(e) = FakePcmSource::from_wav(wav_path) {
                                        reply_err("no_input_device", e);
                                        continue;
                                    }
                                }

                                if wants_sys && !fake_mode && input_wav.is_none() && !wasapi_ffi::has_render_endpoint() {
                                    reply_err(
                                        "system_capture_failed",
                                        "no active Windows audio output endpoint for WASAPI process-isolated loopback".into(),
                                    );
                                    continue;
                                }

                                let worker_count = (wants_sys as usize) + (wants_mic as usize);
                                let remaining = Arc::new(AtomicUsize::new(worker_count));
                                let stop_flag = Arc::new(AtomicBool::new(false));
                                let mut threads = Vec::new();
                                let mut mic_init_rx = None;
                                let mut sys_init_rx = None;

                                if wants_sys {
                                    let (tx, rx) = std_mpsc::sync_channel(1);
                                    sys_init_rx = Some(rx);
                                    threads.push(spawn_capture_worker(
                                        AudioOrigin::System,
                                        None,
                                        fake_mode,
                                        input_wav.clone(),
                                        stop_flag.clone(),
                                        remaining.clone(),
                                        out_tx.clone(),
                                        tx,
                                    ));
                                }
                                if wants_mic {
                                    let (tx, rx) = std_mpsc::sync_channel(1);
                                    mic_init_rx = Some(rx);
                                    threads.push(spawn_capture_worker(
                                        AudioOrigin::Microphone,
                                        input_device.clone(),
                                        fake_mode,
                                        input_wav.clone(),
                                        stop_flag.clone(),
                                        remaining.clone(),
                                        out_tx.clone(),
                                        tx,
                                    ));
                                }

                                // Wait for every requested worker to finish initializing before reporting `started`.
                                let mut actual_mic_dev = input_device.clone();
                                let mut mic_fallback = false;
                                let mut init_err: Option<String> = None;

                                if let Some(rx) = sys_init_rx {
                                    match rx.recv_timeout(Duration::from_secs(6)) {
                                        Ok(WorkerInit::Ready { .. }) => {}
                                        Ok(WorkerInit::Err(e)) => init_err = Some(e),
                                        Err(_) => init_err = Some("system capture initialization timed out".into()),
                                    }
                                }
                                if init_err.is_none() {
                                    if let Some(rx) = mic_init_rx {
                                        match rx.recv_timeout(Duration::from_secs(6)) {
                                            Ok(WorkerInit::Ready { device, fallback }) => {
                                                actual_mic_dev = device;
                                                mic_fallback = fallback;
                                            }
                                            Ok(WorkerInit::Err(e)) => init_err = Some(e),
                                            Err(_) => init_err = Some("microphone initialization timed out".into()),
                                        }
                                    }
                                }

                                if let Some(err) = init_err {
                                    let handle = CaptureHandle { stop_flag, threads };
                                    handle.stop();
                                    reply_err(
                                        if wants_sys && !wants_mic { "system_capture_failed" } else { "no_input_device" },
                                        err,
                                    );
                                    continue;
                                }

                                *capture_slot.lock().unwrap() = Some(CaptureHandle {
                                    stop_flag,
                                    threads,
                                });

                                let mut started = json!({
                                    "event": "started",
                                    "source": source.as_str(),
                                    "sampleRate": UPLINK_SAMPLE_RATE,
                                    "frameBytes": UPLINK_FRAME_BYTES,
                                });
                                if wants_mic {
                                    started["inputDevice"] = actual_mic_dev.map(Value::String).unwrap_or(Value::Null);
                                    started["inputDeviceFallback"] = json!(mic_fallback);
                                    started["echoCancellation"] = json!(false);
                                    if echo_cancellation {
                                        started["echoCancellationError"] = json!("aec_unavailable");
                                    }
                                }
                                if wants_sys {
                                    started["excludedPids"] = json!([std::process::id()]);
                                    started["unlistedPids"] = json!([]);
                                }
                                send_json(&out_tx, started.clone());
                                reply_ok(started);
                            }
                            ControlCommand::IslandUpdate(_)
                            | ControlCommand::IslandConfig(_)
                            | ControlCommand::IslandExitFullscreen { .. } => {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mute_acts_within_a_chunk() {
        let shared = SharedPlaybackState::new();
        let sentence = dsp::pcm16_data(&[1000; 5 * 24_000]);
        let mut played = Vec::new();
        write_at_volume(&sentence, &shared, |piece| {
            played.extend(dsp::int16_samples(piece));
            if played.len() == 24_000 {
                shared.set_volume(0.0);
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(played.len(), 5 * 24_000);
        assert!(played[..24_000].iter().all(|&s| s == 1000));
        assert!(played[24_000..].iter().all(|&s| s == 0));
    }
}
