use serde_json::Value;
use thiserror::Error;

use crate::uplink::AudioOrigin;

/// Frame types on the helper <-> client Unix socket. See macos/PROTOCOL.md.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum IPCMessageType {
    /// UTF-8 JSON object, both directions.
    Control = 0x01,
    /// helper -> main: `[origin u8] + PCM16LE 16 kHz mono`.
    Audio = 0x02,
    /// main -> helper: PCM16LE mono at the current playback rate.
    Playback = 0x03,
}

impl IPCMessageType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0x01 => Some(Self::Control),
            0x02 => Some(Self::Audio),
            0x03 => Some(Self::Playback),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IPCMessage {
    pub msg_type: u8,
    pub payload: Vec<u8>,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum IPCCodecError {
    #[error("IPC payload too large: {0} bytes (max {max})", max = IPCCodec::MAX_PAYLOAD_BYTES)]
    PayloadTooLarge(usize),
}

/// Binary framing: `length:u32be | type:u8 | payload[length]`.
/// `length` counts payload bytes only (the type byte is not included).
pub struct IPCCodec;

impl IPCCodec {
    pub const HEADER_BYTES: usize = 5;
    /// Guard against a corrupt length prefix allocating unbounded memory.
    pub const MAX_PAYLOAD_BYTES: usize = 8 * 1024 * 1024;

    pub fn encode(msg_type: u8, payload: &[u8]) -> Result<Vec<u8>, IPCCodecError> {
        if payload.len() > Self::MAX_PAYLOAD_BYTES {
            return Err(IPCCodecError::PayloadTooLarge(payload.len()));
        }
        let len = payload.len() as u32;
        let mut out = Vec::with_capacity(Self::HEADER_BYTES + payload.len());
        out.extend_from_slice(&len.to_be_bytes());
        out.push(msg_type);
        out.extend_from_slice(payload);
        Ok(out)
    }

    pub fn encode_typed(msg_type: IPCMessageType, payload: &[u8]) -> Result<Vec<u8>, IPCCodecError> {
        Self::encode(msg_type as u8, payload)
    }

    pub fn encode_audio(origin: AudioOrigin, pcm: &[u8]) -> Result<Vec<u8>, IPCCodecError> {
        let mut payload = Vec::with_capacity(1 + pcm.len());
        payload.push(origin as u8);
        payload.extend_from_slice(pcm);
        Self::encode_typed(IPCMessageType::Audio, &payload)
    }

    pub fn encode_control(value: &Value) -> Result<Vec<u8>, IPCCodecError> {
        let data = serde_json::to_vec(value)
            .unwrap_or_else(|_| br#"{"event":"error","code":"internal","message":"unserializable JSON"}"#.to_vec());
        Self::encode_typed(IPCMessageType::Control, &data)
    }
}

/// Incremental decoder: feed arbitrary socket reads, receive complete frames in order.
#[derive(Debug, Default)]
pub struct IPCFrameDecoder {
    buffer: Vec<u8>,
}

impl IPCFrameDecoder {
    pub fn new() -> Self {
        Self { buffer: Vec::new() }
    }

    pub fn pending_byte_count(&self) -> usize {
        self.buffer.len()
    }

    pub fn feed(&mut self, chunk: &[u8]) -> Result<Vec<IPCMessage>, IPCCodecError> {
        self.buffer.extend_from_slice(chunk);
        let mut messages = Vec::new();
        let mut offset = 0usize;
        while self.buffer.len() - offset >= IPCCodec::HEADER_BYTES {
            let len = u32::from_be_bytes([
                self.buffer[offset],
                self.buffer[offset + 1],
                self.buffer[offset + 2],
                self.buffer[offset + 3],
            ]) as usize;
            if len > IPCCodec::MAX_PAYLOAD_BYTES {
                self.buffer.clear();
                return Err(IPCCodecError::PayloadTooLarge(len));
            }
            let end = offset + IPCCodec::HEADER_BYTES + len;
            if self.buffer.len() < end {
                break;
            }
            let msg_type = self.buffer[offset + 4];
            let payload = self.buffer[offset + IPCCodec::HEADER_BYTES..end].to_vec();
            messages.push(IPCMessage { msg_type, payload });
            offset = end;
        }
        if offset > 0 {
            self.buffer.drain(0..offset);
        }
        Ok(messages)
    }
}
