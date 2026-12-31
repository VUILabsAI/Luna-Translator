use std::path::Path;
use std::time::Duration;

use luna_linux_core::{dsp, StreamingResampler, Wav, UPLINK_FRAME_BYTES, UPLINK_SAMPLE_RATE};

/// Headless/WAV audio source for servers, containers, WSL2 without mic hardware, and CI tests.
pub struct FakePcmSource {
    pcm16_16k: Vec<u8>,
    cursor: usize,
    chunk_bytes: usize,
}

impl FakePcmSource {
    pub fn from_wav(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("failed to read WAV {}: {e}", path.display()))?;
        let (rate, raw_mono) = Wav::parse_pcm16_mono(&bytes)
            .ok_or_else(|| format!("invalid or non-PCM16 WAV file: {}", path.display()))?;
        let pcm16_16k = if rate == UPLINK_SAMPLE_RATE {
            raw_mono
        } else {
            let mut rs = StreamingResampler::new(rate, UPLINK_SAMPLE_RATE);
            rs.process_pcm16le(&raw_mono)
        };
        Ok(Self {
            pcm16_16k,
            cursor: 0,
            chunk_bytes: UPLINK_FRAME_BYTES,
        })
    }

    pub fn silence() -> Self {
        Self {
            pcm16_16k: vec![0u8; UPLINK_SAMPLE_RATE as usize * 2], // 1 s loop
            cursor: 0,
            chunk_bytes: UPLINK_FRAME_BYTES,
        }
    }

    #[allow(dead_code)]
    pub fn sine(freq_hz: f64, amplitude: f64) -> Self {
        let samples = dsp::sine(freq_hz, UPLINK_SAMPLE_RATE as f64, 1.0, amplitude);
        Self {
            pcm16_16k: dsp::pcm16_data(&samples),
            cursor: 0,
            chunk_bytes: UPLINK_FRAME_BYTES,
        }
    }

    pub fn next_chunk(&mut self, loop_forever: bool) -> Option<Vec<u8>> {
        if self.pcm16_16k.is_empty() {
            return None;
        }
        if self.cursor >= self.pcm16_16k.len() {
            if loop_forever {
                self.cursor = 0;
            } else {
                return None;
            }
        }
        let end = (self.cursor + self.chunk_bytes).min(self.pcm16_16k.len());
        let mut out = self.pcm16_16k[self.cursor..end].to_vec();
        self.cursor = end;
        if out.len() < self.chunk_bytes {
            out.resize(self.chunk_bytes, 0);
        }
        Some(out)
    }

    pub fn chunk_duration(&self) -> Duration {
        let samples = self.chunk_bytes / 2;
        Duration::from_millis((samples as u64 * 1000) / UPLINK_SAMPLE_RATE as u64)
    }
}
