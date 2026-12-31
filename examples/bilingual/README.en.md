# ZH↔EN Free Conversation (Bilingual) API Example

[简体中文](README.md) · **English**

This standalone Python client connects directly to the **Luna Public Bilingual API** (`wss://simultrans.lunalabs.cn/v1/realtime/translate/bilingual`). Over a **single WebSocket connection**, it automatically detects Chinese and English turns with no manual switching and streams live source transcripts, translations, and voice-cloned audio.

- API Reference: [Bilingual API Docs (`simultrans.lunalabs.cn/api-docs?doc=bilingual`)](https://simultrans.lunalabs.cn/api-docs?doc=bilingual)
- Authentication: `Authorization: Bearer <BILINGUAL_API_KEY>` (also accepts `LUNA_API_KEY`)
- Billing: **2×** single-direction token metering (input audio `7 tokens/s × 2`, combined output text tokens `× 2`, combined output audio `12.5 tokens/s × 2`; source ASR is not billed; `fast` and `slow` share the same rate)

## Install & Run

Requires Python 3.11+ and a 16 kHz mono PCM16 WAV recording.

```sh
python3 -m pip install -r examples/bilingual/requirements.txt
export BILINGUAL_API_KEY="<YOUR_API_KEY>"

# Live source transcripts + translations (default fast mode)
python3 examples/bilingual/bilingual.py input.wav

# Robust mode (slow) and save 24 kHz mono f32le translated speech per direction
python3 examples/bilingual/bilingual.py input.wav --mod slow --audio-dir audio

# Optional bidirectional hotwords (up to 20 pairs)
python3 examples/bilingual/bilingual.py input.wav \
  --hotwords '[{"zh":"临窗席位","en":"window seats"},{"zh":"登机口","en":"boarding gate"}]'
```

Optional environment variables:
- `BILINGUAL_WS_URL`: override `wss://simultrans.lunalabs.cn/v1/realtime/translate/bilingual`
- `BILINGUAL_HOTWORDS`: default JSON array of `{"zh","en"}` pairs

## Key Events

- `start` parameters: `mod` (`fast` | `slow`), `enable_asr`, `enable_tts`, `hotwords` (`[{"zh":"...","en":"..."}]`)
- Server events: `session_opened`, `started`, `vad_started`, `asr_partial` / `asr_final`, `direction` (`zh_to_en` | `en_to_zh`), `translation`, `speech_chunk` (followed by binary `pcm_f32le`), `speech_done`, `segment_complete`, `vad_complete`, `usage`, `completed`

## Offline Unit Tests (No API Key Required)

```sh
python3 -m unittest discover -s examples/bilingual -p 'test_*.py'
```
