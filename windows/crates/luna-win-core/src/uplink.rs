/// Uplink wire format shared with mobile and macOS:
/// PCM16LE mono 16 kHz, 80 ms per frame (2560 bytes).
pub const UPLINK_SAMPLE_RATE: u32 = 16_000;
pub const UPLINK_FRAME_MS: usize = 80;
pub const UPLINK_FRAME_SAMPLES: usize = (UPLINK_SAMPLE_RATE as usize) * UPLINK_FRAME_MS / 1000; // 1280
pub const UPLINK_FRAME_BYTES: usize = UPLINK_FRAME_SAMPLES * 2; // 2560

/// Chunk size used by the community WebSocket stream (100 ms @ 16 kHz mono PCM16LE).
pub const COMMUNITY_WS_CHUNK_BYTES: usize = 3200;

/// Origin byte prefixed to every `0x02` uplink payload.
/// Values 1 and 2 match the backend dual-source split byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AudioOrigin {
    System = 1,
    Microphone = 2,
}

impl AudioOrigin {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::System),
            2 => Some(Self::Microphone),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Microphone => "microphone",
        }
    }
}

/// Re-chunks an arbitrary stream of PCM bytes into exact fixed-size frames.
#[derive(Debug, Clone)]
pub struct FrameChunker {
    frame_bytes: usize,
    pending: Vec<u8>,
}

impl FrameChunker {
    pub fn new(frame_bytes: usize) -> Self {
        assert!(frame_bytes > 0, "frame_bytes must be positive");
        Self {
            frame_bytes,
            pending: Vec::new(),
        }
    }

    pub fn default_uplink() -> Self {
        Self::new(UPLINK_FRAME_BYTES)
    }

    pub fn frame_bytes(&self) -> usize {
        self.frame_bytes
    }

    pub fn pending_byte_count(&self) -> usize {
        self.pending.len()
    }

    /// Appends bytes and returns every complete frame now available, in order.
    pub fn append(&mut self, data: &[u8]) -> Vec<Vec<u8>> {
        if data.is_empty() {
            return Vec::new();
        }
        self.pending.extend_from_slice(data);
        if self.pending.len() < self.frame_bytes {
            return Vec::new();
        }
        let count = self.pending.len() / self.frame_bytes;
        let mut frames = Vec::with_capacity(count);
        let mut offset = 0usize;
        for _ in 0..count {
            frames.push(self.pending[offset..offset + self.frame_bytes].to_vec());
            offset += self.frame_bytes;
        }
        self.pending.drain(0..offset);
        frames
    }

    /// Returns the partial tail (if any) and empties the chunker.
    /// When `pad_with_silence` is true, zero-pads the tail to a full frame.
    pub fn flush(&mut self, pad_with_silence: bool) -> Option<Vec<u8>> {
        if self.pending.is_empty() {
            return None;
        }
        let mut tail = std::mem::take(&mut self.pending);
        if pad_with_silence && tail.len() < self.frame_bytes {
            tail.resize(self.frame_bytes, 0);
        }
        Some(tail)
    }

    pub fn reset(&mut self) {
        self.pending.clear();
    }
}

impl Default for FrameChunker {
    fn default() -> Self {
        Self::default_uplink()
    }
}
