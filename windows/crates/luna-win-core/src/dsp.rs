/// DSP helpers matching `macos/Sources/LunaAudioCore/DSP.swift`, plus multi-chunk WAV parsing
/// and stateful streaming resampling for Linux audio capture/playback pipelines.
pub fn int16_samples(data: &[u8]) -> Vec<i16> {
    data.chunks_exact(2)
        .map(|b| i16::from_le_bytes([b[0], b[1]]))
        .collect()
}

pub fn pcm16_data(samples: &[i16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(samples.len() * 2);
    for &s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

/// RMS normalized to full scale (`0.0..=1.0`).
pub fn rms(samples: &[i16]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f64 = samples
        .iter()
        .map(|&s| {
            let x = (s as f64) / 32768.0;
            x * x
        })
        .sum();
    (sum / (samples.len() as f64)).sqrt()
}

pub fn dbfs(rms_value: f64) -> f64 {
    if rms_value <= 1e-6 {
        return -120.0;
    }
    20.0 * rms_value.log10()
}

/// Fraction of total signal energy that sits at `frequency` (Goertzel, evaluated in blocks).
pub fn tone_ratio(samples: &[i16], sample_rate: f64, frequency: f64, block_size: usize) -> f64 {
    if block_size == 0 || samples.len() < block_size || sample_rate <= 0.0 {
        return 0.0;
    }
    let omega = 2.0 * std::f64::consts::PI * frequency / sample_rate;
    let coeff = 2.0 * omega.cos();
    let mut tone_energy = 0.0;
    let mut total_energy = 0.0;
    let mut start = 0usize;
    while start + block_size <= samples.len() {
        let mut s1 = 0.0;
        let mut s2 = 0.0;
        let mut energy = 0.0;
        for &raw in &samples[start..start + block_size] {
            let x = (raw as f64) / 32768.0;
            energy += x * x;
            let s0 = x + coeff * s1 - s2;
            s2 = s1;
            s1 = s0;
        }
        let power = s1 * s1 + s2 * s2 - coeff * s1 * s2;
        tone_energy += 2.0 * power / (block_size as f64);
        total_energy += energy;
        start += block_size;
    }
    let analysed = start as f64;
    if analysed <= 0.0 || (total_energy / analysed) <= 1e-9 {
        return 0.0;
    }
    (tone_energy / total_energy).min(1.0)
}

pub fn sine(frequency: f64, sample_rate: f64, seconds: f64, amplitude: f64) -> Vec<i16> {
    let count = (sample_rate * seconds).max(0.0) as usize;
    let step = 2.0 * std::f64::consts::PI * frequency / sample_rate;
    (0..count)
        .map(|i| {
            let v = (amplitude * (step * (i as f64)).sin() * 32767.0).round();
            v.clamp(-32767.0, 32767.0) as i16
        })
        .collect()
}

pub struct Wav;

impl Wav {
    /// 44-byte canonical RIFF/WAVE header + PCM16LE mono data.
    pub fn pcm16_mono(sample_rate: u32, pcm: &[u8]) -> Vec<u8> {
        let data_len = pcm.len() as u32;
        let mut out = Vec::with_capacity(44 + pcm.len());
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36u32.saturating_add(data_len)).to_le_bytes());
        out.extend_from_slice(b"WAVE");
        out.extend_from_slice(b"fmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes()); // PCM
        out.extend_from_slice(&1u16.to_le_bytes()); // mono
        out.extend_from_slice(&sample_rate.to_le_bytes());
        out.extend_from_slice(&(sample_rate * 2).to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes()); // block align
        out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_len.to_le_bytes());
        out.extend_from_slice(pcm);
        out
    }

    /// Parses PCM16LE WAV data (mono or multi-channel, supporting extra RIFF chunks like LIST/JUNK).
    /// Returns `(sample_rate, channels, raw_pcm_bytes)`.
    pub fn parse_pcm16(data: &[u8]) -> Option<(u32, u16, Vec<u8>)> {
        if data.len() < 44 || &data[0..4] != b"RIFF" || &data[8..12] != b"WAVE" {
            return None;
        }
        let mut offset = 12usize;
        let mut sample_rate: Option<u32> = None;
        let mut channels: Option<u16> = None;
        let mut bits_per_sample: Option<u16> = None;
        let mut audio_format: Option<u16> = None;
        let mut pcm_bytes: Option<Vec<u8>> = None;

        while offset + 8 <= data.len() {
            let chunk_id = &data[offset..offset + 4];
            let chunk_size = u32::from_le_bytes([
                data[offset + 4],
                data[offset + 5],
                data[offset + 6],
                data[offset + 7],
            ]) as usize;
            let body_start = offset + 8;
            let body_end = body_start.checked_add(chunk_size)?;
            if body_end > data.len() {
                return None;
            }
            if chunk_id == b"fmt " && chunk_size >= 16 {
                audio_format = Some(u16::from_le_bytes([data[body_start], data[body_start + 1]]));
                channels = Some(u16::from_le_bytes([data[body_start + 2], data[body_start + 3]]));
                sample_rate = Some(u32::from_le_bytes([
                    data[body_start + 4],
                    data[body_start + 5],
                    data[body_start + 6],
                    data[body_start + 7],
                ]));
                bits_per_sample = Some(u16::from_le_bytes([data[body_start + 14], data[body_start + 15]]));
            } else if chunk_id == b"data" {
                pcm_bytes = Some(data[body_start..body_end].to_vec());
            }
            // RIFF chunks are word-aligned (pad byte when odd size).
            offset = body_end + (chunk_size & 1);
            if sample_rate.is_some() && pcm_bytes.is_some() {
                break;
            }
        }

        if audio_format != Some(1) || bits_per_sample != Some(16) {
            return None;
        }
        let sr = sample_rate?;
        let ch = channels?;
        if !(8_000..=192_000).contains(&sr) || !(1..=16).contains(&ch) {
            return None;
        }
        let pcm = pcm_bytes?;
        let frame_bytes = (ch as usize) * 2;
        if pcm.is_empty() || pcm.len() % frame_bytes != 0 {
            return None;
        }
        Some((sr, ch, pcm))
    }

    /// Parses a WAV file and downmixes to mono PCM16LE if needed.
    pub fn parse_pcm16_mono(data: &[u8]) -> Option<(u32, Vec<u8>)> {
        let (sr, ch, raw) = Self::parse_pcm16(data)?;
        if ch == 1 {
            return Some((sr, raw));
        }
        let samples = int16_samples(&raw);
        let mono = downmix_to_mono(&samples, ch as usize);
        Some((sr, pcm16_data(&mono)))
    }
}

pub fn downmix_to_mono(samples: &[i16], channels: usize) -> Vec<i16> {
    if channels <= 1 {
        return samples.to_vec();
    }
    samples
        .chunks_exact(channels)
        .map(|frame| {
            let sum: i32 = frame.iter().map(|&s| s as i32).sum();
            (sum / (channels as i32)).clamp(-32768, 32767) as i16
        })
        .collect()
}

/// Stateful linear-interpolating streaming resampler for real-time PCM16LE mono audio.
/// Maintains fractional phase and last sample across chunk boundaries to avoid clicks.
#[derive(Debug, Clone)]
pub struct StreamingResampler {
    in_rate: u32,
    out_rate: u32,
    phase: f64,
    prev_sample: Option<f32>,
}

impl StreamingResampler {
    pub fn new(in_rate: u32, out_rate: u32) -> Self {
        assert!(in_rate > 0 && out_rate > 0, "sample rates must be > 0");
        Self {
            in_rate,
            out_rate,
            phase: 0.0,
            prev_sample: None,
        }
    }

    pub fn in_rate(&self) -> u32 {
        self.in_rate
    }

    pub fn out_rate(&self) -> u32 {
        self.out_rate
    }

    pub fn reset(&mut self) {
        self.phase = 0.0;
        self.prev_sample = None;
    }

    pub fn process_i16(&mut self, input: &[i16]) -> Vec<i16> {
        if input.is_empty() {
            return Vec::new();
        }
        if self.in_rate == self.out_rate {
            self.prev_sample = input.last().map(|&s| s as f32);
            return input.to_vec();
        }

        let step = (self.in_rate as f64) / (self.out_rate as f64);
        let estimated = ((input.len() as f64) / step).ceil() as usize + 4;
        let mut out = Vec::with_capacity(estimated);

        let n = input.len() as f64;
        let prev = self.prev_sample.unwrap_or(input[0] as f32);

        while self.phase < n {
            let sample_f = if self.phase < 0.0 {
                let frac = self.phase + 1.0;
                prev + ((input[0] as f32) - prev) * (frac as f32)
            } else {
                let idx = self.phase.floor() as usize;
                let frac = (self.phase - (idx as f64)) as f32;
                let a = input[idx] as f32;
                if idx + 1 < input.len() {
                    let b = input[idx + 1] as f32;
                    a + (b - a) * frac
                } else {
                    // Hold boundary until next chunk provides sample n.
                    break;
                }
            };
            out.push(sample_f.round().clamp(-32768.0, 32767.0) as i16);
            self.phase += step;
        }

        self.phase -= n;
        self.prev_sample = Some(input[input.len() - 1] as f32);
        out
    }

    pub fn process_pcm16le(&mut self, pcm: &[u8]) -> Vec<u8> {
        let samples = int16_samples(pcm);
        let resampled = self.process_i16(&samples);
        pcm16_data(&resampled)
    }

    pub fn process_pcm16le_interleaved(&mut self, pcm: &[u8], channels: usize) -> Vec<u8> {
        let samples = int16_samples(pcm);
        let mono = downmix_to_mono(&samples, channels);
        let resampled = self.process_i16(&mono);
        pcm16_data(&resampled)
    }
}
