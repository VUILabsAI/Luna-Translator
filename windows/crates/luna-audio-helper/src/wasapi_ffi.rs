//! Headless WASAPI + MMDevice audio backend.
//!
//! Uses `ActivateAudioInterfaceAsync(VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK)` with
//! `PROCESS_LOOPBACK_MODE_EXCLUDE_TARGET_PROCESS_TREE` for self-excluded system
//! audio capture (Windows 10 Build 20348+ / Windows 11), requiring zero virtual
//! audio drivers and never modifying the user's default playback device.

#[cfg(not(windows))]
use serde_json::{json, Value};

#[cfg(windows)]
mod imp {
    use std::mem::size_of;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{mpsc, Arc};
    use std::time::{Duration, Instant};

    use luna_win_core::{dsp, StreamingResampler, UPLINK_SAMPLE_RATE};
    use serde_json::{json, Value};
    use windows::core::{implement, Interface, HRESULT, PCWSTR};
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
    use windows::Win32::Foundation::{S_FALSE, S_OK, RPC_E_CHANGED_MODE};
    use windows::Win32::Media::Audio::{
        eCapture, eConsole, eRender, ActivateAudioInterfaceAsync,
        IActivateAudioInterfaceAsyncOperation, IActivateAudioInterfaceCompletionHandler,
        IActivateAudioInterfaceCompletionHandler_Impl, IAudioCaptureClient, IAudioClient,
        IAudioRenderClient, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator,
        AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
        AUDCLNT_STREAMFLAGS_LOOPBACK, AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
        AUDIOCLIENT_ACTIVATION_PARAMS, AUDIOCLIENT_ACTIVATION_PARAMS_0,
        AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK, AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS,
        DEVICE_STATE_ACTIVE, PROCESS_LOOPBACK_MODE_EXCLUDE_TARGET_PROCESS_TREE,
        VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK, WAVEFORMATEX, WAVEFORMATEXTENSIBLE,
        WAVE_FORMAT_PCM,
    };
    use windows::Win32::Media::KernelStreaming::WAVE_FORMAT_EXTENSIBLE;
    use windows::Win32::Media::Multimedia::KSDATAFORMAT_SUBTYPE_IEEE_FLOAT;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
        COINIT_MULTITHREADED, STGM_READ,
    };

    const WAVE_FORMAT_IEEE_FLOAT_TAG: u16 = 0x0003;
    const CAPTURE_BUFFER_100NS: i64 = 1_000_000; // 100 ms
    const PLAYBACK_BUFFER_100NS: i64 = 2_000_000; // 200 ms

    pub struct ComGuard {
        should_uninit: bool,
    }

    impl ComGuard {
        pub fn init_mta() -> Result<Self, String> {
            let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            if hr == S_OK || hr == S_FALSE {
                Ok(Self { should_uninit: true })
            } else if hr == RPC_E_CHANGED_MODE {
                Ok(Self { should_uninit: false })
            } else {
                Err(format!("CoInitializeEx failed: 0x{:08X}", hr.0 as u32))
            }
        }

        pub fn init_mta_strict() -> Result<Self, String> {
            let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            if hr == S_OK || hr == S_FALSE {
                Ok(Self { should_uninit: true })
            } else if hr == RPC_E_CHANGED_MODE {
                Err("COM thread is not MTA; refusing cross-apartment activation".into())
            } else {
                Err(format!("CoInitializeEx failed: 0x{:08X}", hr.0 as u32))
            }
        }
    }

    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.should_uninit {
                unsafe { CoUninitialize() };
            }
        }
    }

    struct SendAudioClient(IAudioClient);
    // Safety: Both ActivateAudioInterfaceAsync completion handler and caller initialize COM MTA.
    unsafe impl Send for SendAudioClient {}

    #[implement(IActivateAudioInterfaceCompletionHandler)]
    struct ActivationHandler {
        tx: std::sync::Mutex<Option<mpsc::SyncSender<Result<SendAudioClient, String>>>>,
    }

    impl IActivateAudioInterfaceCompletionHandler_Impl for ActivationHandler_Impl {
        fn ActivateCompleted(
            &self,
            activateoperation: Option<&IActivateAudioInterfaceAsyncOperation>,
        ) -> windows::core::Result<()> {
            let res = (|| -> Result<SendAudioClient, String> {
                let op = activateoperation
                    .ok_or_else(|| "missing activation operation".to_string())?;
                let mut hr = HRESULT(0);
                let mut unk = None;
                unsafe { op.GetActivateResult(&mut hr, &mut unk) }
                    .map_err(|e| format!("GetActivateResult failed: {e}"))?;
                if hr.is_err() {
                    return Err(format!("GetActivateResult HRESULT: 0x{:08X}", hr.0 as u32));
                }
                let unk = unk.ok_or_else(|| "activation returned null interface".to_string())?;
                let client: IAudioClient = unk
                    .cast()
                    .map_err(|e| format!("cast to IAudioClient failed: {e}"))?;
                Ok(SendAudioClient(client))
            })();
            if let Ok(mut guard) = self.tx.lock() {
                if let Some(tx) = guard.take() {
                    let _ = tx.send(res);
                }
            }
            Ok(())
        }
    }

    fn pwstr_to_string(p: windows::core::PWSTR) -> String {
        if p.is_null() {
            return String::new();
        }
        unsafe { p.to_string().unwrap_or_default() }
    }

    fn device_id(dev: &IMMDevice) -> Option<String> {
        let id = unsafe { dev.GetId().ok()? };
        let s = pwstr_to_string(id);
        unsafe { CoTaskMemFree(Some(id.0 as *const _)) };
        if s.is_empty() { None } else { Some(s) }
    }

    fn device_friendly_name(dev: &IMMDevice) -> String {
        unsafe {
            let Ok(store) = dev.OpenPropertyStore(STGM_READ) else {
                return "Unknown Audio Device".into();
            };
            let Ok(pv) = store.GetValue(&PKEY_Device_FriendlyName) else {
                return "Unknown Audio Device".into();
            };
            let name = pv.to_string();
            if name.is_empty() {
                "Unknown Audio Device".into()
            } else {
                name
            }
        }
    }

    fn device_channels(dev: &IMMDevice) -> u16 {
        unsafe {
            let Ok(client) = dev.Activate::<IAudioClient>(CLSCTX_ALL, None) else {
                return 2;
            };
            let Ok(fmt) = client.GetMixFormat() else {
                return 2;
            };
            let ch = if fmt.is_null() { 2 } else { (*fmt).nChannels.max(1) };
            CoTaskMemFree(Some(fmt as *const _));
            ch
        }
    }

    fn infer_transport(name: &str) -> &'static str {
        let lower = name.to_ascii_lowercase();
        if lower.contains("bluetooth") || lower.contains("airpods") || lower.contains("蓝牙") {
            "bluetooth"
        } else if lower.contains("usb") {
            "usb"
        } else if lower.contains("hdmi") {
            "hdmi"
        } else if lower.contains("displayport") {
            "displayport"
        } else if lower.contains("virtual") || lower.contains("vb-cable") || lower.contains("cable") {
            "virtual"
        } else {
            "built_in"
        }
    }

    fn infer_listening(name: &str) -> &'static str {
        let lower = name.to_ascii_lowercase();
        if lower.contains("headphone")
            || lower.contains("headset")
            || lower.contains("earphone")
            || lower.contains("buds")
            || name.contains("耳机")
        {
            "headphones"
        } else {
            "speakers"
        }
    }

    fn enumerator() -> Result<IMMDeviceEnumerator, String> {
        unsafe {
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|e| format!("CoCreateInstance(MMDeviceEnumerator) failed: {e}"))
        }
    }

    pub fn has_render_endpoint() -> bool {
        let Ok(_com) = ComGuard::init_mta() else {
            return false;
        };
        let Ok(en) = enumerator() else {
            return false;
        };
        unsafe { en.GetDefaultAudioEndpoint(eRender, eConsole).is_ok() }
    }

    pub fn list_devices_json(fake_mode: bool) -> Value {
        if fake_mode {
            return json!({
                "inputs": [{
                    "uid": "fake-mic",
                    "name": "Fake Microphone",
                    "transport": "virtual",
                    "isDefault": true,
                    "channels": 1
                }],
                "outputs": [{
                    "uid": "fake-speaker",
                    "name": "Fake Speakers",
                    "transport": "virtual",
                    "isDefault": true,
                    "channels": 2,
                    "listening": "speakers"
                }],
                "defaultInput": "fake-mic",
                "defaultOutput": "fake-speaker",
                "audioBackend": "fake"
            });
        }
        let Ok(_com) = ComGuard::init_mta() else {
            return json!({
                "inputs": [],
                "outputs": [],
                "defaultInput": Value::Null,
                "defaultOutput": Value::Null,
                "audioBackend": "unavailable"
            });
        };
        let Ok(en) = enumerator() else {
            return json!({
                "inputs": [],
                "outputs": [],
                "defaultInput": Value::Null,
                "defaultOutput": Value::Null,
                "audioBackend": "unavailable"
            });
        };

        let default_in = unsafe { en.GetDefaultAudioEndpoint(eCapture, eConsole).ok() }
            .and_then(|d| device_id(&d));
        let default_out = unsafe { en.GetDefaultAudioEndpoint(eRender, eConsole).ok() }
            .and_then(|d| device_id(&d));

        let mut inputs = Vec::new();
        if let Ok(col) = unsafe { en.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE) } {
            let count = unsafe { col.GetCount().unwrap_or(0) };
            for i in 0..count {
                if let Ok(dev) = unsafe { col.Item(i) } {
                    let Some(uid) = device_id(&dev) else { continue };
                    let name = device_friendly_name(&dev);
                    let is_default = default_in.as_deref() == Some(uid.as_str());
                    inputs.push(json!({
                        "uid": uid,
                        "name": name,
                        "transport": infer_transport(&name),
                        "isDefault": is_default,
                        "channels": device_channels(&dev),
                    }));
                }
            }
        }

        let mut outputs = Vec::new();
        if let Ok(col) = unsafe { en.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) } {
            let count = unsafe { col.GetCount().unwrap_or(0) };
            for i in 0..count {
                if let Ok(dev) = unsafe { col.Item(i) } {
                    let Some(uid) = device_id(&dev) else { continue };
                    let name = device_friendly_name(&dev);
                    let is_default = default_out.as_deref() == Some(uid.as_str());
                    outputs.push(json!({
                        "uid": uid,
                        "name": name,
                        "transport": infer_transport(&name),
                        "isDefault": is_default,
                        "channels": device_channels(&dev),
                        "listening": infer_listening(&name),
                    }));
                }
            }
        }

        json!({
            "inputs": inputs,
            "outputs": outputs,
            "defaultInput": default_in,
            "defaultOutput": default_out,
            "audioBackend": "wasapi"
        })
    }

    fn make_pcm16_mono_fmt(sample_rate: u32) -> WAVEFORMATEX {
        WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 1,
            nSamplesPerSec: sample_rate,
            nAvgBytesPerSec: sample_rate * 2,
            nBlockAlign: 2,
            wBitsPerSample: 16,
            cbSize: 0,
        }
    }

    fn make_f32_stereo_fmt(sample_rate: u32) -> WAVEFORMATEX {
        WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_IEEE_FLOAT_TAG,
            nChannels: 2,
            nSamplesPerSec: sample_rate,
            nAvgBytesPerSec: sample_rate * 8,
            nBlockAlign: 8,
            wBitsPerSample: 32,
            cbSize: 0,
        }
    }

    #[derive(Clone, Copy)]
    enum SampleEncoding {
        Pcm16,
        Pcm32,
        Float32,
    }

    #[derive(Clone, Copy)]
    struct RawFmt {
        encoding: SampleEncoding,
        channels: usize,
        sample_rate: u32,
        block_align: usize,
    }

    unsafe fn inspect_wavefmt(fmt: *const WAVEFORMATEX) -> Result<RawFmt, String> {
        if fmt.is_null() {
            return Err("null WAVEFORMATEX".into());
        }
        let wf = &*fmt;
        let tag = wf.wFormatTag;
        let bits = wf.wBitsPerSample;
        let cb_size = wf.cbSize;
        let ch = wf.nChannels as usize;
        let sr = wf.nSamplesPerSec;
        let ba = wf.nBlockAlign as usize;
        if !(1..=32).contains(&ch) || !(8_000..=384_000).contains(&sr) {
            return Err(format!("invalid audio format channels={ch} sampleRate={sr}"));
        }
        let (encoding, bytes_per_sample) = if tag == WAVE_FORMAT_PCM as u16 {
            match bits {
                16 => (SampleEncoding::Pcm16, 2usize),
                32 => (SampleEncoding::Pcm32, 4usize),
                other => return Err(format!("unsupported PCM bit depth: {other}")),
            }
        } else if tag == WAVE_FORMAT_IEEE_FLOAT_TAG && bits == 32 {
            (SampleEncoding::Float32, 4usize)
        } else if tag == WAVE_FORMAT_EXTENSIBLE as u16 && cb_size >= 22 {
            let ext = &*(fmt as *const WAVEFORMATEXTENSIBLE);
            let sub = std::ptr::addr_of!(ext.SubFormat).read_unaligned();
            if sub == KSDATAFORMAT_SUBTYPE_IEEE_FLOAT && bits == 32 {
                (SampleEncoding::Float32, 4usize)
            } else if bits == 16 {
                (SampleEncoding::Pcm16, 2usize)
            } else if bits == 32 {
                (SampleEncoding::Pcm32, 4usize)
            } else {
                return Err(format!("unsupported extensible bit depth: {bits}"));
            }
        } else {
            return Err(format!("unsupported audio format tag={tag} bits={bits}"));
        };
        let min_ba = ch.checked_mul(bytes_per_sample).ok_or("block_align overflow")?;
        if ba < min_ba {
            return Err(format!("invalid block_align={ba} < {min_ba}"));
        }
        Ok(RawFmt {
            encoding,
            channels: ch,
            sample_rate: sr,
            block_align: ba,
        })
    }

    fn convert_to_mono_pcm16(raw: &[u8], frames: usize, fmt: RawFmt, silent: bool) -> Vec<u8> {
        if silent {
            return vec![0u8; frames * 2];
        }
        let mut out = Vec::with_capacity(frames * 2);
        for f in 0..frames {
            let base = f * fmt.block_align;
            if base + fmt.block_align > raw.len() {
                break;
            }
            let mut sum = 0.0f32;
            match fmt.encoding {
                SampleEncoding::Pcm16 => {
                    for c in 0..fmt.channels {
                        let off = base + c * 2;
                        let s = i16::from_le_bytes([raw[off], raw[off + 1]]);
                        sum += (s as f32) / 32768.0;
                    }
                }
                SampleEncoding::Pcm32 => {
                    for c in 0..fmt.channels {
                        let off = base + c * 4;
                        let s = i32::from_le_bytes([raw[off], raw[off + 1], raw[off + 2], raw[off + 3]]);
                        sum += (s as f32) / 2_147_483_648.0;
                    }
                }
                SampleEncoding::Float32 => {
                    for c in 0..fmt.channels {
                        let off = base + c * 4;
                        let s = f32::from_le_bytes([raw[off], raw[off + 1], raw[off + 2], raw[off + 3]]);
                        sum += s;
                    }
                }
            }
            let avg = (sum / (fmt.channels as f32)).clamp(-1.0, 1.0);
            let sample = (avg * 32767.0).round() as i16;
            out.extend_from_slice(&sample.to_le_bytes());
        }
        out
    }

    fn resolve_device_by_uid(
        en: &IMMDeviceEnumerator,
        flow: windows::Win32::Media::Audio::EDataFlow,
        uid: Option<&str>,
    ) -> Result<(IMMDevice, String, bool), String> {
        let want_default = match uid {
            None => true,
            Some(s) if s.trim().is_empty() || s.eq_ignore_ascii_case("default") => true,
            _ => false,
        };
        if want_default {
            let dev = unsafe { en.GetDefaultAudioEndpoint(flow, eConsole) }
                .map_err(|e| format!("no default audio endpoint: {e}"))?;
            let id = device_id(&dev).unwrap_or_default();
            return Ok((dev, id, false));
        }
        let target = uid.unwrap();
        let wide: Vec<u16> = target.encode_utf16().chain(std::iter::once(0)).collect();
        match unsafe { en.GetDevice(PCWSTR(wide.as_ptr())) } {
            Ok(dev) => {
                let id = device_id(&dev).unwrap_or_else(|| target.to_string());
                Ok((dev, id, false))
            }
            Err(_) => {
                if flow == eCapture {
                    // PROTOCOL.md: unknown input device falls back to system default with inputDeviceFallback=true.
                    let dev = unsafe { en.GetDefaultAudioEndpoint(flow, eConsole) }
                        .map_err(|e| format!("no default capture endpoint: {e}"))?;
                    let id = device_id(&dev).unwrap_or_default();
                    Ok((dev, id, true))
                } else {
                    Err(format!("output device '{target}' not found"))
                }
            }
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[repr(C)]
    struct RawPropVariantBlob {
        vt: u16,
        w_reserved1: u16,
        w_reserved2: u16,
        w_reserved3: u16,
        cb_size: u32,
        _pad: u32,
        p_blob_data: *mut u8,
    }

    #[cfg(target_arch = "x86_64")]
    const _: () = {
        assert!(size_of::<RawPropVariantBlob>() == 24);
        assert!(std::mem::offset_of!(RawPropVariantBlob, cb_size) == 8);
        assert!(std::mem::offset_of!(RawPropVariantBlob, p_blob_data) == 16);
    };

    #[cfg(not(target_arch = "x86_64"))]
    fn activate_process_loopback(_exclude_pid: u32) -> Result<IAudioClient, String> {
        Err("WASAPI process-isolated loopback layout is currently gated to x86_64".into())
    }

    #[cfg(target_arch = "x86_64")]
    fn activate_process_loopback(exclude_pid: u32) -> Result<IAudioClient, String> {
        const VT_BLOB_VAL: u16 = 65;
        let params = AUDIOCLIENT_ACTIVATION_PARAMS {
            ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
            Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
                ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                    TargetProcessId: exclude_pid,
                    ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_EXCLUDE_TARGET_PROCESS_TREE,
                },
            },
        };
        let raw_pv = RawPropVariantBlob {
            vt: VT_BLOB_VAL,
            w_reserved1: 0,
            w_reserved2: 0,
            w_reserved3: 0,
            cb_size: size_of::<AUDIOCLIENT_ACTIVATION_PARAMS>() as u32,
            _pad: 0,
            p_blob_data: &params as *const _ as *mut u8,
        };
        // Borrow as &PROPVARIANT without transferring ownership so `Drop` never calls PropVariantClear on stack memory.
        let pv_ref = unsafe { &*(&raw_pv as *const RawPropVariantBlob as *const windows_core::PROPVARIANT) };

        let (tx, rx) = mpsc::sync_channel::<Result<SendAudioClient, String>>(1);
        let handler: IActivateAudioInterfaceCompletionHandler = ActivationHandler {
            tx: std::sync::Mutex::new(Some(tx)),
        }
        .into();

        let _op = unsafe {
            ActivateAudioInterfaceAsync(
                VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
                &IAudioClient::IID,
                Some(pv_ref),
                &handler,
            )
        }
        .map_err(|e| format!("WASAPI process-isolated loopback unavailable: {e}"))?;

        match rx.recv_timeout(Duration::from_secs(5)) {
            Ok(Ok(wrapped)) => Ok(wrapped.0),
            Ok(Err(e)) => Err(format!("WASAPI process-isolated loopback failed: {e}")),
            Err(_) => Err("WASAPI process-isolated loopback activation timed out".into()),
        }
    }

    pub fn capture_mic_loop(
        device_uid: Option<&str>,
        stop_flag: Arc<AtomicBool>,
        init_tx: Option<mpsc::SyncSender<Result<(String, bool), String>>>,
        mut on_pcm16_16k: impl FnMut(&[u8]),
    ) -> Result<(String, bool), String> {
        let notify = |tx: &mut Option<mpsc::SyncSender<Result<(String, bool), String>>>, res: Result<(String, bool), String>| {
            if let Some(t) = tx.take() {
                let _ = t.send(res);
            }
        };
        let mut init_tx = init_tx;
        let _com = match ComGuard::init_mta() {
            Ok(c) => c,
            Err(e) => { notify(&mut init_tx, Err(e.clone())); return Err(e); }
        };
        let en = match enumerator() {
            Ok(e) => e,
            Err(e) => { notify(&mut init_tx, Err(e.clone())); return Err(e); }
        };
        let (dev, resolved_id, fallback) = match resolve_device_by_uid(&en, eCapture, device_uid) {
            Ok(v) => v,
            Err(e) => { notify(&mut init_tx, Err(e.clone())); return Err(e); }
        };

        // Activate a fresh IAudioClient per Initialize attempt (failed Initialize cannot be reused reliably).
        let desired = make_pcm16_mono_fmt(UPLINK_SAMPLE_RATE);
        let auto_flags = AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
        let (client, raw_fmt) = match (|| -> Result<(IAudioClient, RawFmt), String> {
            let c1: IAudioClient = unsafe { dev.Activate(CLSCTX_ALL, None) }
                .map_err(|e| format!("activate capture client failed: {e}"))?;
            if unsafe {
                c1.Initialize(AUDCLNT_SHAREMODE_SHARED, auto_flags, CAPTURE_BUFFER_100NS, 0, &desired, None)
            }
            .is_ok()
            {
                return Ok((
                    c1,
                    RawFmt {
                        encoding: SampleEncoding::Pcm16,
                        channels: 1,
                        sample_rate: UPLINK_SAMPLE_RATE,
                        block_align: 2,
                    },
                ));
            }
            drop(c1);
            let c2: IAudioClient = unsafe { dev.Activate(CLSCTX_ALL, None) }
                .map_err(|e| format!("reactivate capture client failed: {e}"))?;
            let mix_ptr = unsafe { c2.GetMixFormat() }
                .map_err(|e| format!("GetMixFormat failed: {e}"))?;
            let parsed = unsafe { inspect_wavefmt(mix_ptr) };
            let init_res = unsafe {
                c2.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, CAPTURE_BUFFER_100NS, 0, mix_ptr, None)
            };
            unsafe { CoTaskMemFree(Some(mix_ptr as *const _)) };
            init_res.map_err(|e| format!("mic IAudioClient::Initialize failed: {e}"))?;
            Ok((c2, parsed?))
        })() {
            Ok(v) => v,
            Err(e) => { notify(&mut init_tx, Err(e.clone())); return Err(e); }
        };

        let capture: IAudioCaptureClient = match unsafe { client.GetService() } {
            Ok(c) => c,
            Err(e) => {
                let msg = format!("GetService(IAudioCaptureClient) failed: {e}");
                notify(&mut init_tx, Err(msg.clone()));
                return Err(msg);
            }
        };
        if let Err(e) = unsafe { client.Start() } {
            let msg = format!("mic Start failed: {e}");
            notify(&mut init_tx, Err(msg.clone()));
            return Err(msg);
        }
        notify(&mut init_tx, Ok((resolved_id.clone(), fallback)));

        let mut resampler = StreamingResampler::new(raw_fmt.sample_rate, UPLINK_SAMPLE_RATE);
        while !stop_flag.load(Ordering::Relaxed) {
            let mut got_packet = false;
            loop {
                let pkt = match unsafe { capture.GetNextPacketSize() } {
                    Ok(n) => n,
                    Err(e) => {
                        let _ = unsafe { client.Stop() };
                        return Err(format!("GetNextPacketSize failed: {e}"));
                    }
                };
                if pkt == 0 {
                    break;
                }
                got_packet = true;
                let mut data_ptr = std::ptr::null_mut();
                let mut frames = 0u32;
                let mut flags = 0u32;
                if let Err(e) = unsafe { capture.GetBuffer(&mut data_ptr, &mut frames, &mut flags, None, None) } {
                    let _ = unsafe { client.Stop() };
                    return Err(format!("GetBuffer failed: {e}"));
                }
                let silent = (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0;
                let byte_len = match (frames as usize).checked_mul(raw_fmt.block_align) {
                    Some(n) => n,
                    None => {
                        let _ = unsafe { capture.ReleaseBuffer(frames) };
                        let _ = unsafe { client.Stop() };
                        return Err("capture buffer length overflow".into());
                    }
                };
                let slice = if silent || data_ptr.is_null() {
                    &[][..]
                } else {
                    unsafe { std::slice::from_raw_parts(data_ptr, byte_len) }
                };
                let mono = convert_to_mono_pcm16(slice, frames as usize, raw_fmt, silent || data_ptr.is_null());
                if let Err(e) = unsafe { capture.ReleaseBuffer(frames) } {
                    let _ = unsafe { client.Stop() };
                    return Err(format!("ReleaseBuffer failed: {e}"));
                }
                if raw_fmt.sample_rate == UPLINK_SAMPLE_RATE {
                    on_pcm16_16k(&mono);
                } else {
                    let rs = resampler.process_pcm16le(&mono);
                    if !rs.is_empty() {
                        on_pcm16_16k(&rs);
                    }
                }
            }
            if !got_packet {
                std::thread::sleep(Duration::from_millis(10));
            }
        }
        let _ = unsafe { client.Stop() };
        Ok((resolved_id, fallback))
    }

    /// Captures system audio excluding `exclude_pid`'s entire process tree.
    /// Fail-closed: never falls back to microphone or unisolated loopback.
    pub fn capture_system_isolated_loop(
        exclude_pid: u32,
        stop_flag: Arc<AtomicBool>,
        init_tx: Option<mpsc::SyncSender<Result<(), String>>>,
        mut on_pcm16_16k: impl FnMut(&[u8]),
    ) -> Result<(), String> {
        let notify = |tx: &mut Option<mpsc::SyncSender<Result<(), String>>>, res: Result<(), String>| {
            if let Some(t) = tx.take() {
                let _ = t.send(res);
            }
        };
        let mut init_tx = init_tx;
        let _com = match ComGuard::init_mta_strict() {
            Ok(c) => c,
            Err(e) => { notify(&mut init_tx, Err(e.clone())); return Err(e); }
        };
        if !has_render_endpoint() {
            let msg = "no active Windows audio output endpoint for system loopback capture".to_string();
            notify(&mut init_tx, Err(msg.clone()));
            return Err(msg);
        }

        let pcm16 = make_pcm16_mono_fmt(UPLINK_SAMPLE_RATE);
        let f32_48 = make_f32_stereo_fmt(48_000);
        let loop_auto = AUDCLNT_STREAMFLAGS_LOOPBACK
            | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
            | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;

        let attempts = [
            (pcm16, loop_auto, RawFmt { encoding: SampleEncoding::Pcm16, channels: 1, sample_rate: UPLINK_SAMPLE_RATE, block_align: 2 }),
            (f32_48, loop_auto, RawFmt { encoding: SampleEncoding::Float32, channels: 2, sample_rate: 48_000, block_align: 8 }),
            (f32_48, AUDCLNT_STREAMFLAGS_LOOPBACK, RawFmt { encoding: SampleEncoding::Float32, channels: 2, sample_rate: 48_000, block_align: 8 }),
        ];

        let mut chosen: Option<(IAudioClient, RawFmt)> = None;
        let mut last_err = String::new();
        for (fmt, flags, raw_fmt) in attempts {
            let client = match activate_process_loopback(exclude_pid) {
                Ok(c) => c,
                Err(e) => { last_err = e; break; }
            };
            match unsafe { client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, CAPTURE_BUFFER_100NS, 0, &fmt, None) } {
                Ok(()) => { chosen = Some((client, raw_fmt)); break; }
                Err(e) => { last_err = format!("Initialize failed: {e}"); }
            }
        }
        let (client, raw_fmt) = match chosen {
            Some(v) => v,
            None => {
                let msg = format!("WASAPI process-isolated loopback failed: {last_err}");
                notify(&mut init_tx, Err(msg.clone()));
                return Err(msg);
            }
        };

        let capture: IAudioCaptureClient = match unsafe { client.GetService() } {
            Ok(c) => c,
            Err(e) => {
                let msg = format!("GetService(IAudioCaptureClient) failed: {e}");
                notify(&mut init_tx, Err(msg.clone()));
                return Err(msg);
            }
        };
        if let Err(e) = unsafe { client.Start() } {
            let msg = format!("loopback Start failed: {e}");
            notify(&mut init_tx, Err(msg.clone()));
            return Err(msg);
        }
        notify(&mut init_tx, Ok(()));

        let mut resampler = StreamingResampler::new(raw_fmt.sample_rate, UPLINK_SAMPLE_RATE);
        let mut last_packet = Instant::now();
        let mut last_silence = Instant::now();
        let silence_20ms = vec![0u8; (UPLINK_SAMPLE_RATE as usize / 50) * 2]; // 640 bytes

        while !stop_flag.load(Ordering::Relaxed) {
            let mut got_packet = false;
            loop {
                let pkt = match unsafe { capture.GetNextPacketSize() } {
                    Ok(n) => n,
                    Err(e) => {
                        let _ = unsafe { client.Stop() };
                        return Err(format!("loopback GetNextPacketSize failed: {e}"));
                    }
                };
                if pkt == 0 {
                    break;
                }
                got_packet = true;
                last_packet = Instant::now();
                let mut data_ptr = std::ptr::null_mut();
                let mut frames = 0u32;
                let mut flags = 0u32;
                if let Err(e) = unsafe { capture.GetBuffer(&mut data_ptr, &mut frames, &mut flags, None, None) } {
                    let _ = unsafe { client.Stop() };
                    return Err(format!("loopback GetBuffer failed: {e}"));
                }
                let silent = (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0;
                let byte_len = match (frames as usize).checked_mul(raw_fmt.block_align) {
                    Some(n) => n,
                    None => {
                        let _ = unsafe { capture.ReleaseBuffer(frames) };
                        let _ = unsafe { client.Stop() };
                        return Err("loopback buffer length overflow".into());
                    }
                };
                let slice = if silent || data_ptr.is_null() {
                    &[][..]
                } else {
                    unsafe { std::slice::from_raw_parts(data_ptr, byte_len) }
                };
                let mono = convert_to_mono_pcm16(slice, frames as usize, raw_fmt, silent || data_ptr.is_null());
                if let Err(e) = unsafe { capture.ReleaseBuffer(frames) } {
                    let _ = unsafe { client.Stop() };
                    return Err(format!("loopback ReleaseBuffer failed: {e}"));
                }
                if raw_fmt.sample_rate == UPLINK_SAMPLE_RATE {
                    on_pcm16_16k(&mono);
                } else {
                    let rs = resampler.process_pcm16le(&mono);
                    if !rs.is_empty() {
                        on_pcm16_16k(&rs);
                    }
                }
            }
            if !got_packet {
                if last_packet.elapsed() >= Duration::from_millis(40)
                    && last_silence.elapsed() >= Duration::from_millis(20)
                {
                    on_pcm16_16k(&silence_20ms);
                    last_silence = Instant::now();
                } else {
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
        }
        let _ = unsafe { client.Stop() };
        Ok(())
    }

    // Field order matters: Rust drops fields top-to-bottom, so COM interfaces (`render`, `client`)
    // MUST be dropped BEFORE `_com` (`CoUninitialize`).
    pub struct WasapiPlayer {
        render: IAudioRenderClient,
        client: IAudioClient,
        _com: ComGuard,
        buffer_frames: u32,
        fmt: RawFmt,
        resampler: StreamingResampler,
        in_rate: u32,
    }

    impl WasapiPlayer {
        pub fn open(output_uid: Option<&str>, in_rate: u32) -> Result<Self, String> {
            let com = ComGuard::init_mta()?;
            let en = enumerator()?;
            let (dev, _, _) = resolve_device_by_uid(&en, eRender, output_uid)?;

            let target_rate = 48_000u32;
            let desired = make_pcm16_mono_fmt(target_rate);
            let auto_flags = AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;

            let (client, fmt) = {
                let c1: IAudioClient = unsafe { dev.Activate(CLSCTX_ALL, None) }
                    .map_err(|e| format!("activate render client failed: {e}"))?;
                if unsafe {
                    c1.Initialize(AUDCLNT_SHAREMODE_SHARED, auto_flags, PLAYBACK_BUFFER_100NS, 0, &desired, None)
                }
                .is_ok()
                {
                    (
                        c1,
                        RawFmt {
                            encoding: SampleEncoding::Pcm16,
                            channels: 1,
                            sample_rate: target_rate,
                            block_align: 2,
                        },
                    )
                } else {
                    drop(c1);
                    let c2: IAudioClient = unsafe { dev.Activate(CLSCTX_ALL, None) }
                        .map_err(|e| format!("reactivate render client failed: {e}"))?;
                    let mix_ptr = unsafe { c2.GetMixFormat() }
                        .map_err(|e| format!("render GetMixFormat failed: {e}"))?;
                    let parsed = unsafe { inspect_wavefmt(mix_ptr) };
                    let init_res = unsafe {
                        c2.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, PLAYBACK_BUFFER_100NS, 0, mix_ptr, None)
                    };
                    unsafe { CoTaskMemFree(Some(mix_ptr as *const _)) };
                    init_res.map_err(|e| format!("render Initialize failed: {e}"))?;
                    (c2, parsed?)
                }
            };

            let buffer_frames = unsafe { client.GetBufferSize() }
                .map_err(|e| format!("GetBufferSize failed: {e}"))?;
            let render: IAudioRenderClient = unsafe { client.GetService() }
                .map_err(|e| format!("GetService(IAudioRenderClient) failed: {e}"))?;
            unsafe { client.Start() }.map_err(|e| format!("render Start failed: {e}"))?;

            Ok(Self {
                render,
                client,
                _com: com,
                buffer_frames,
                fmt,
                resampler: StreamingResampler::new(in_rate, fmt.sample_rate),
                in_rate,
            })
        }

        pub fn set_input_rate(&mut self, in_rate: u32) {
            if self.in_rate != in_rate {
                self.in_rate = in_rate;
                self.resampler = StreamingResampler::new(in_rate, self.fmt.sample_rate);
            }
        }

        pub fn write_pcm16le(&mut self, pcm16: &[u8]) -> Result<(), String> {
            let dummy = std::sync::atomic::AtomicU64::new(0);
            self.write_pcm16le_checked(pcm16, &dummy, 0)
        }

        pub fn write_pcm16le_checked(
            &mut self,
            pcm16: &[u8],
            clear_gen: &std::sync::atomic::AtomicU64,
            my_gen: u64,
        ) -> Result<(), String> {
            let mono = if self.in_rate == self.fmt.sample_rate {
                pcm16.to_vec()
            } else {
                self.resampler.process_pcm16le(pcm16)
            };
            let samples = dsp::int16_samples(&mono);
            let mut offset = 0usize;
            let deadline = Instant::now() + Duration::from_secs(3);
            while offset < samples.len() {
                if my_gen < clear_gen.load(Ordering::Relaxed) {
                    return Ok(());
                }
                if Instant::now() > deadline {
                    return Err("playback buffer stalled".into());
                }
                let padding = unsafe { self.client.GetCurrentPadding() }
                    .map_err(|e| format!("GetCurrentPadding failed: {e}"))?;
                let avail = self.buffer_frames.saturating_sub(padding) as usize;
                if avail == 0 {
                    std::thread::sleep(Duration::from_millis(5));
                    continue;
                }
                let take = avail.min(samples.len() - offset);
                let ptr = unsafe { self.render.GetBuffer(take as u32) }
                    .map_err(|e| format!("render GetBuffer failed: {e}"))?;
                let byte_len = take * self.fmt.block_align;
                let dst = unsafe { std::slice::from_raw_parts_mut(ptr, byte_len) };
                for f in 0..take {
                    let s_i16 = samples[offset + f];
                    let base = f * self.fmt.block_align;
                    match self.fmt.encoding {
                        SampleEncoding::Pcm16 => {
                            let bytes = s_i16.to_le_bytes();
                            for c in 0..self.fmt.channels {
                                dst[base + c * 2] = bytes[0];
                                dst[base + c * 2 + 1] = bytes[1];
                            }
                        }
                        SampleEncoding::Pcm32 => {
                            let bytes = ((s_i16 as i32) << 16).to_le_bytes();
                            for c in 0..self.fmt.channels {
                                dst[base + c * 4..base + c * 4 + 4].copy_from_slice(&bytes);
                            }
                        }
                        SampleEncoding::Float32 => {
                            let bytes = ((s_i16 as f32) / 32768.0).to_le_bytes();
                            for c in 0..self.fmt.channels {
                                dst[base + c * 4..base + c * 4 + 4].copy_from_slice(&bytes);
                            }
                        }
                    }
                }
                unsafe { self.render.ReleaseBuffer(take as u32, 0) }
                    .map_err(|e| format!("render ReleaseBuffer failed: {e}"))?;
                offset += take;
            }
            Ok(())
        }

        pub fn flush(&mut self) {
            let _ = unsafe { self.client.Stop() };
            let _ = unsafe { self.client.Reset() };
            let _ = unsafe { self.client.Start() };
            self.resampler = StreamingResampler::new(self.in_rate, self.fmt.sample_rate);
        }

        pub fn drain(&mut self) {
            let deadline = Instant::now() + Duration::from_millis(400);
            while Instant::now() < deadline {
                let padding = unsafe { self.client.GetCurrentPadding().unwrap_or(0) };
                if padding == 0 {
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            let _ = unsafe { self.client.Stop() };
        }
    }

    impl Drop for WasapiPlayer {
        fn drop(&mut self) {
            let _ = unsafe { self.client.Stop() };
        }
    }
}

#[cfg(windows)]
pub use imp::{
    capture_mic_loop, capture_system_isolated_loop, has_render_endpoint, list_devices_json,
    WasapiPlayer,
};

#[cfg(not(windows))]
pub fn has_render_endpoint() -> bool {
    false
}

#[cfg(not(windows))]
pub fn list_devices_json(fake_mode: bool) -> Value {
    json!({
        "inputs": if fake_mode { json!([{ "uid": "fake-mic", "name": "Fake Microphone", "transport": "virtual", "isDefault": true, "channels": 1 }]) } else { json!([]) },
        "outputs": if fake_mode { json!([{ "uid": "fake-speaker", "name": "Fake Speakers", "transport": "virtual", "isDefault": true, "channels": 2, "listening": "speakers" }]) } else { json!([]) },
        "defaultInput": if fake_mode { json!("fake-mic") } else { Value::Null },
        "defaultOutput": if fake_mode { json!("fake-speaker") } else { Value::Null },
        "audioBackend": if fake_mode { "fake" } else { "unavailable" }
    })
}

#[cfg(not(windows))]
pub fn capture_mic_loop(
    _device_uid: Option<&str>,
    _stop_flag: std::sync::Arc<std::sync::atomic::AtomicBool>,
    init_tx: Option<std::sync::mpsc::SyncSender<Result<(String, bool), String>>>,
    _on_pcm16_16k: impl FnMut(&[u8]),
) -> Result<(String, bool), String> {
    let err = "WASAPI is only available on Windows".to_string();
    if let Some(tx) = init_tx {
        let _ = tx.send(Err(err.clone()));
    }
    Err(err)
}

#[cfg(not(windows))]
pub fn capture_system_isolated_loop(
    _exclude_pid: u32,
    _stop_flag: std::sync::Arc<std::sync::atomic::AtomicBool>,
    init_tx: Option<std::sync::mpsc::SyncSender<Result<(), String>>>,
    _on_pcm16_16k: impl FnMut(&[u8]),
) -> Result<(), String> {
    let err = "WASAPI process-isolated loopback is only available on Windows".to_string();
    if let Some(tx) = init_tx {
        let _ = tx.send(Err(err.clone()));
    }
    Err(err)
}

#[cfg(not(windows))]
pub struct WasapiPlayer;

#[cfg(not(windows))]
impl WasapiPlayer {
    pub fn open(_output_uid: Option<&str>, _in_rate: u32) -> Result<Self, String> {
        Err("WASAPI is only available on Windows".into())
    }
    pub fn set_input_rate(&mut self, _in_rate: u32) {}
    pub fn write_pcm16le(&mut self, _pcm16: &[u8]) -> Result<(), String> {
        Err("WASAPI is only available on Windows".into())
    }
    pub fn write_pcm16le_checked(
        &mut self,
        _pcm16: &[u8],
        _clear_gen: &std::sync::atomic::AtomicU64,
        _my_gen: u64,
    ) -> Result<(), String> {
        Err("WASAPI is only available on Windows".into())
    }
    pub fn flush(&mut self) {}
    pub fn drain(&mut self) {}
}
