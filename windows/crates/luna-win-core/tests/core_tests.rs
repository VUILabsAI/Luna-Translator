use std::path::PathBuf;

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use luna_win_core::{
    default_daemon_pipe_name, dsp, validate_pipe_name, AudioOrigin, CaptionState,
    CaptionStateEffect, ControlCommand, ControlParser, EndpointValidator, FrameChunker, IPCCodec,
    IPCCodecError, IPCFrameDecoder, IPCMessageType, LiveCaption, Provider, StreamingResampler,
    StreamEvent, Wav, WorkspaceConfig, UPLINK_FRAME_BYTES, UPLINK_FRAME_SAMPLES,
};
use serde_json::json;

#[test]
fn uplink_frame_size_matches_mobile_and_macos() {
    assert_eq!(UPLINK_FRAME_BYTES, 2560);
    assert_eq!(UPLINK_FRAME_SAMPLES, 1280);
}

#[test]
fn chunker_emits_exact_frames_across_irregular_chunks() {
    let mut chunker = FrameChunker::default_uplink();
    let source: Vec<u8> = (0..10_000).map(|i| (i % 251) as u8).collect();
    let sizes = [341, 160, 3000, 1, 2559, 2560, 1379];
    let mut emitted = Vec::new();
    let mut offset = 0usize;
    let mut idx = 0usize;
    while offset < source.len() {
        let end = (offset + sizes[idx % sizes.len()]).min(source.len());
        emitted.extend(chunker.append(&source[offset..end]));
        offset = end;
        idx += 1;
    }
    assert_eq!(emitted.len(), 10_000 / 2560);
    assert!(emitted.iter().all(|f| f.len() == 2560));
    let flat: Vec<u8> = emitted.into_iter().flatten().collect();
    assert_eq!(flat, source[..flat.len()]);
    assert_eq!(chunker.pending_byte_count(), 10_000 % 2560);
}

#[test]
fn chunker_flush_pads_tail_with_silence() {
    let mut chunker = FrameChunker::new(8);
    assert!(chunker.append(&[1, 2, 3]).is_empty());
    assert_eq!(chunker.flush(true), Some(vec![1, 2, 3, 0, 0, 0, 0, 0]));
    assert_eq!(chunker.flush(true), None);
    let _ = chunker.append(&[9, 9]);
    assert_eq!(chunker.flush(false), Some(vec![9, 9]));
}

#[test]
fn ipc_codec_layout_and_audio_origin() {
    let frame = IPCCodec::encode(0x03, &[0xAA, 0xBB, 0xCC]).unwrap();
    assert_eq!(frame, vec![0, 0, 0, 3, 0x03, 0xAA, 0xBB, 0xCC]);

    let big = IPCCodec::encode(0x01, &vec![0u8; 0x0102]).unwrap();
    assert_eq!(&big[0..5], &[0, 0, 0x01, 0x02, 0x01]);

    let pcm = vec![7u8; UPLINK_FRAME_BYTES];
    let audio = IPCCodec::encode_audio(AudioOrigin::Microphone, &pcm).unwrap();
    assert_eq!(audio.len(), 5 + 1 + 2560);
    assert_eq!(&audio[0..6], &[0, 0, 0x0A, 0x01, 0x02, 2]);

    assert_eq!(AudioOrigin::from_u8(0), None);
    assert_eq!(AudioOrigin::from_u8(1), Some(AudioOrigin::System));
    assert_eq!(AudioOrigin::from_u8(2), Some(AudioOrigin::Microphone));
    assert_eq!(AudioOrigin::Microphone.name(), "microphone");
}

#[test]
fn ipc_decoder_handles_split_coalesced_and_oversized() {
    let a = IPCCodec::encode_control(&json!({ "cmd": "ping", "id": 1 })).unwrap();
    let b = IPCCodec::encode_typed(IPCMessageType::Playback, &[1, 2, 3, 4]).unwrap();
    let c = IPCCodec::encode_typed(IPCMessageType::Control, &[]).unwrap();
    let mut stream = Vec::new();
    stream.extend_from_slice(&a);
    stream.extend_from_slice(&b);
    stream.extend_from_slice(&c);

    let mut slow = IPCFrameDecoder::new();
    let mut slow_msgs = Vec::new();
    for byte in &stream {
        slow_msgs.extend(slow.feed(&[*byte]).unwrap());
    }
    let mut fast = IPCFrameDecoder::new();
    let fast_msgs = fast.feed(&stream).unwrap();
    assert_eq!(slow_msgs, fast_msgs);
    assert_eq!(fast_msgs.len(), 3);
    assert_eq!(fast_msgs[0].msg_type, 0x01);
    assert_eq!(fast_msgs[1].payload, vec![1, 2, 3, 4]);
    assert!(fast_msgs[2].payload.is_empty());
    assert_eq!(fast.pending_byte_count(), 0);

    let mut oversized = IPCFrameDecoder::new();
    assert_eq!(
        oversized.feed(&[0xFF, 0xFF, 0xFF, 0xFF, 0x01]),
        Err(IPCCodecError::PayloadTooLarge(0xFFFF_FFFF))
    );
}

#[test]
fn control_parser_canonical_aliases_and_errors() {
    let req = ControlParser::parse(br#"{"cmd":"start","source":"dual","inputDevice":"X","excludePids":[12,34]}"#).unwrap();
    assert_eq!(
        req.command,
        ControlCommand::Start {
            source: luna_win_core::CaptureSource::Dual,
            input_device: Some("X".into()),
            exclude_pids: vec![12, 34],
            echo_cancellation: false,
        }
    );

    let req = ControlParser::parse(br#"{"cmd":"startCapture","source":"microphone","echoCancellation":"yes"}"#).unwrap();
    assert_eq!(
        req.command,
        ControlCommand::Start {
            source: luna_win_core::CaptureSource::Mic,
            input_device: None,
            exclude_pids: vec![],
            echo_cancellation: false,
        }
    );

    let req = ControlParser::parse(br#"{"cmd":"startCapture","source":"microphone","echoCancellation":true}"#).unwrap();
    assert!(matches!(req.command, ControlCommand::Start { echo_cancellation: true, .. }));

    let req = ControlParser::parse(br#"{"cmd":"setPlaybackFormat","sampleRate":16000}"#).unwrap();
    assert_eq!(req.command, ControlCommand::Play { sample_rate: 16000, volume: None });

    let req = ControlParser::parse(br#"{"cmd":"setOutputDevice","deviceId":null}"#).unwrap();
    assert_eq!(req.command, ControlCommand::SetOutput { device: None });

    let req = ControlParser::parse(br#"{"cmd":"clearPlayback","id":7}"#).unwrap();
    assert_eq!(req.id, Some(json!(7)));

    assert_eq!(ControlParser::parse(b"[1]").unwrap_err().code, "bad_json");
    assert_eq!(ControlParser::parse(br#"{"cmd":"explode"}"#).unwrap_err().code, "unknown_command");
    assert!(ControlParser::parse(br#"{"cmd":"start","source":"camera"}"#).is_err());
    assert!(ControlParser::parse(br#"{"cmd":"play","sampleRate":5}"#).is_err());
}

#[test]
fn dsp_tone_ratio_wav_and_resampler() {
    let tone = dsp::sine(1000.0, 16000.0, 1.0, 0.3);
    assert!(dsp::tone_ratio(&tone, 16000.0, 1000.0, 1600) > 0.95);
    let other = dsp::sine(440.0, 16000.0, 1.0, 0.3);
    assert!(dsp::tone_ratio(&other, 16000.0, 1000.0, 1600) < 0.01);
    let mixed: Vec<i16> = tone.iter().zip(&other).map(|(&a, &b)| (a / 2) + (b / 2)).collect();
    let ratio = dsp::tone_ratio(&mixed, 16000.0, 1000.0, 1600);
    assert!((ratio - 0.5).abs() < 0.05, "ratio={ratio}");
    assert_eq!(dsp::tone_ratio(&vec![0i16; 16000], 16000.0, 1000.0, 1600), 0.0);

    let samples: Vec<i16> = vec![0, 1, -1, i16::MAX, i16::MIN, 1234];
    let pcm = dsp::pcm16_data(&samples);
    assert_eq!(dsp::int16_samples(&pcm), samples);
    let wav = Wav::pcm16_mono(16000, &pcm);
    assert_eq!(wav.len(), 44 + pcm.len());
    let (sr, parsed_pcm) = Wav::parse_pcm16_mono(&wav).unwrap();
    assert_eq!(sr, 16000);
    assert_eq!(parsed_pcm, pcm);

    // Resample 48 kHz sine to 16 kHz across chunks and verify tone stays at 1 kHz.
    let tone48 = dsp::sine(1000.0, 48000.0, 0.5, 0.4);
    let mut rs = StreamingResampler::new(48000, 16000);
    let mut out16 = Vec::new();
    for chunk in tone48.chunks(960) {
        out16.extend(rs.process_i16(chunk));
    }
    assert!(out16.len() > 7900 && out16.len() <= 8010, "len={}", out16.len());
    assert!(dsp::tone_ratio(&out16, 16000.0, 1000.0, 1600) > 0.9);
}

#[test]
fn parses_cross_language_macos_fixtures() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let fixtures_dir = manifest_dir.join("../../../macos/Tests/LunaAudioCoreTests/Fixtures");
    assert!(fixtures_dir.exists(), "missing fixtures at {}", fixtures_dir.display());

    for file in [
        "island-config-2026-11.json",
        "island-config-locale.json",
        "island-config-subtitles.json",
    ] {
        let bytes = std::fs::read(fixtures_dir.join(file)).unwrap();
        let req = ControlParser::parse(&bytes).unwrap();
        assert!(matches!(req.command, ControlCommand::IslandConfig(_)), "fixture {file}");
    }

    let meeting_bytes = std::fs::read(fixtures_dir.join("meeting-mini.json")).unwrap();
    let meeting_json: serde_json::Value = serde_json::from_slice(&meeting_bytes).unwrap();
    let update_payload = serde_json::to_vec(&json!({
        "cmd": "island.update",
        "snapshot": meeting_json["snapshot"]
    }))
    .unwrap();
    let req = ControlParser::parse(&update_payload).unwrap();
    assert!(matches!(req.command, ControlCommand::IslandUpdate(_)));
}

#[test]
fn endpoint_validator_security_rules() {
    assert_eq!(EndpointValidator::validate("http://localhost:8088").unwrap().as_str(), "http://localhost:8088/");
    assert_eq!(EndpointValidator::validate("http://127.0.0.1:8088").unwrap().as_str(), "http://127.0.0.1:8088/");
    assert_eq!(EndpointValidator::validate("http://[::1]:8088").unwrap().as_str(), "http://[::1]:8088/");
    assert_eq!(EndpointValidator::validate("https://translate.example.com").unwrap().as_str(), "https://translate.example.com/");

    let with_user_info = ["https://", "demoUser", ":", "demoPass", "@translate.example.com"].concat();
    assert!(EndpointValidator::validate("http://translate.example.com").is_err());
    assert!(EndpointValidator::validate(&with_user_info).is_err());
    assert!(EndpointValidator::validate("https://translate.example.com?token=abc").is_err());
    assert!(EndpointValidator::validate("https://translate.example.com#frag").is_err());
    assert!(EndpointValidator::validate("ftp://localhost:8088").is_err());
    assert!(EndpointValidator::validate("   ").is_err());

    let local = EndpointValidator::validate("http://localhost:8088").unwrap();
    assert_eq!(EndpointValidator::websocket_url(&local).unwrap().as_str(), "ws://localhost:8088/ws/translate");
    let remote = EndpointValidator::validate("https://translate.example.com").unwrap();
    assert_eq!(EndpointValidator::websocket_url(&remote).unwrap().as_str(), "wss://translate.example.com/ws/translate");
}

#[test]
fn workspace_config_and_language_clamping() {
    let config = WorkspaceConfig {
        community: Some(true),
        event_schema_version: Some(1),
        default_provider: "openai".into(),
        providers: vec![
            Provider { id: "demo".into(), ready: true, source_languages: None, target_languages: None, audio_target_languages: None },
            Provider { id: "openai".into(), ready: true, source_languages: None, target_languages: None, audio_target_languages: None },
            Provider { id: "luna".into(), ready: false, source_languages: None, target_languages: None, audio_target_languages: None },
        ],
        consumer_source_languages: vec!["zh".into(), "en".into()],
        consumer_target_languages: vec!["zh".into(), "en".into(), "ja".into()],
    };
    assert_eq!(config.preferred_provider_id(), "openai");
    assert_eq!(config.providers[1].label(), "OpenAI Realtime");
    assert_eq!(config.initial_language_pair(None), ("zh".into(), "en".into()));

    let json = r#"{
      "community": true,
      "eventSchemaVersion": 1,
      "defaultProvider": "luna",
      "providers": [
        { "id": "demo", "ready": true, "sourceLanguages": ["zh", "en"], "targetLanguages": ["zh", "en", "ja"], "audioTargetLanguages": ["zh", "en", "ja"] },
        { "id": "luna", "ready": true, "sourceLanguages": ["zh", "en", "de", "fr", "yue"], "targetLanguages": ["zh", "en", "de", "yue"], "audioTargetLanguages": ["zh", "en", "de", "yue"] },
        { "id": "legacy", "ready": true }
      ],
      "consumerSourceLanguages": ["zh", "en"],
      "consumerTargetLanguages": ["zh", "en", "ja"]
    }"#;
    let parsed: WorkspaceConfig = serde_json::from_str(json).unwrap();
    assert_eq!(parsed.source_languages("luna"), &["zh", "en", "de", "fr", "yue"]);
    assert_eq!(parsed.target_languages("luna"), &["zh", "en", "de", "yue"]);
    assert_eq!(parsed.audio_target_languages("luna"), &["zh", "en", "de", "yue"]);
    assert_eq!(parsed.source_languages("legacy"), &["zh", "en"]);
    assert_eq!(parsed.clamped_language_pair("luna", "de", "yue"), ("de".into(), "yue".into()));
    assert_eq!(parsed.clamped_language_pair("demo", "de", "yue"), ("zh".into(), "en".into()));
}

#[test]
fn caption_state_confirmed_draft_and_audio_ordering() {
    let mut state = CaptionState::default();
    assert_eq!(state.apply(&StreamEvent { event_type: "source_update".into(), text: Some("你好".into()), ..Default::default() }).unwrap(), CaptionStateEffect::None);
    assert_eq!(state.apply(&StreamEvent { event_type: "translation_delta".into(), text: Some("Hello".into()), ..Default::default() }).unwrap(), CaptionStateEffect::None);
    assert_eq!(state.apply(&StreamEvent { event_type: "translation_delta".into(), text: Some(" world".into()), ..Default::default() }).unwrap(), CaptionStateEffect::None);
    assert_eq!(state.original.text, "你好");
    assert_eq!(state.translation.text, "Hello world");

    let pcm = vec![1u8, 2, 3, 4];
    let b64 = BASE64.encode(&pcm);
    assert!(state.apply(&StreamEvent { event_type: "audio".into(), audio: Some(b64.clone()), ..Default::default() }).is_err());

    assert_eq!(state.apply(&StreamEvent { event_type: "audio_config".into(), sample_rate: Some(24000), ..Default::default() }).unwrap(), CaptionStateEffect::None);
    assert_eq!(
        state.apply(&StreamEvent { event_type: "audio".into(), audio: Some(b64), ..Default::default() }).unwrap(),
        CaptionStateEffect::PlayAudio { pcm, sample_rate: 24000 }
    );
    assert_eq!(state.received_audio_chunks, 1);
    assert_eq!(state.apply(&StreamEvent { event_type: "state".into(), state: Some("finished".into()), ..Default::default() }).unwrap(), CaptionStateEffect::Finished);

    let mut cap = LiveCaption::new();
    cap.confirm("Night");
    cap.text = "Nice weather".into();
    assert_eq!(cap.draft(), "Nice weather");
    cap.text = "Nig".into();
    assert_eq!(cap.draft(), "Nig");

    let mut s2 = CaptionState::default();
    s2.apply(&StreamEvent { event_type: "source_update".into(), text: Some("你".into()), ..Default::default() }).unwrap();
    assert_eq!(s2.original.draft(), "你");
    s2.apply(&StreamEvent { event_type: "source_done".into(), text: Some("你好。".into()), ..Default::default() }).unwrap();
    assert_eq!(s2.original.draft(), "");
    s2.apply(&StreamEvent { event_type: "source_update".into(), text: Some("你好。下午🌙".into()), ..Default::default() }).unwrap();
    assert_eq!(s2.original.draft(), "下午🌙");
}

#[test]
fn pipe_name_validation_rules() {
    assert_eq!(
        validate_pipe_name(r"\\.\pipe\luna-community-test").unwrap(),
        r"\\.\pipe\luna-community-test"
    );
    assert!(validate_pipe_name(r"\\.\PIPE\luna-ci-1").is_ok());
    assert!(validate_pipe_name(r"C:\temp\luna.sock").is_err());
    assert!(validate_pipe_name(r"\\.\pipe\").is_err());
    assert!(validate_pipe_name(r"\\.\pipe\..\evil").is_err());
    assert!(validate_pipe_name(r"\\.\pipe\a\b").is_err());
    assert!(validate_pipe_name(r"\\.\pipe\a/b").is_err());
    assert!(validate_pipe_name("\\\\.\\pipe\\luna\0bad").is_err());
    assert!(validate_pipe_name("12345678界abc").is_err());
    assert!(validate_pipe_name(r"\\.\pipe\   ").is_err());
    assert!(validate_pipe_name("\\\\.\\pipe\\bad\nleaf").is_err());
    assert_eq!(
        default_daemon_pipe_name("S-1-5-21-1001"),
        r"\\.\pipe\luna-community-daemon-S-1-5-21-1001"
    );
    assert_eq!(
        default_daemon_pipe_name("user name/domain"),
        r"\\.\pipe\luna-community-daemon-user-name-domain"
    );
    assert_eq!(
        default_daemon_pipe_name("///"),
        r"\\.\pipe\luna-community-daemon-default"
    );
}

