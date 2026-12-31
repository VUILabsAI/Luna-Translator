# Model Providers & Realtime Protocol

[简体中文](providers.md) · **English**

Luna Translator's open-source community edition ships the Web client, iOS client, and Go relay backend. Model credentials always stay on the Go backend and are never exposed to browsers or mobile clients.

---

## Option 1: Luna Public API (Recommended — Dedicated Interpreting)

API docs & key access: https://simultrans.lunalabs.cn/api-docs (**14 input languages, 19 output languages**, including Cantonese `yue` audio, structured terminology hotwords, and optional VAD; join [Issue #90](https://github.com/VUILabsAI/Luna-Translator/issues/90) to compare providers and contribute benchmark datasets).

```dotenv
DEMO_MODE=false
LUNA_API_KEY=your-luna-api-key
LUNA_WS_URL=wss://simultrans.lunalabs.cn/v1/realtime/translate
LUNA_ENABLE_VAD=false
LUNA_HOTWORDS='[{"source":"West Lake","target":"西湖"}]'
```

- Adapter location: `backend/providers/lunapublic/`. Sends `action=start` (`source_lang`, `target_lang`, `enable_tts=true`, `tts_backend=lunasi-tts-sc`, `voice_mode=preset`, `voice=avery`), streams `16 kHz` mono PCM16 binary frames (max 1 s per frame), and finishes with `action=finish`.
- The [Luna Public API](https://simultrans.lunalabs.cn/api-docs) supports **14 input languages and 19 output languages** (including Cantonese `yue` text + audio).
- `LUNA_HOTWORDS` accepts up to 20 structured `{"source","target"}` pairs (1–50 characters each).
- **Direct Realtime Interpretation API (`X-API-Key`, `/v1/interpret/stream`)**: If you are integrating VUI Labs simultaneous interpreting directly into your own application rather than running the self-hosted Bearer relay above, use the **[Global / Overseas API Reference (`doc.vuilabs.ai`)](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret)** (`wss://api.vuilabs.ai/v1/interpret/stream`) outside Mainland China, or the **[Mainland China API Reference (`doc.vuilabs.cn`)](https://doc.vuilabs.cn/api-reference/live-translate/)** (`wss://api.vuilabs.cn/v1/interpret/stream`) in Mainland China. See [`examples/quickstart/`](../examples/quickstart/README.en.md).

- `MAX_SEGMENT_SECONDS` (all providers, default `45`) bounds how long one live source caption segment can stay open during continuous non-silent audio. `0` disables the cap; `1`–`9` are raised to `10`. See `docs/engineering-streaming.md`.
- `CAPTION_STABILIZER_ENABLED` (all providers, default `false`) hides repeated live captions and previews that briefly get shorter.

### ZH↔EN Free Conversation (Bilingual) API

Alongside single-direction `/v1/realtime/translate`, the Luna Public API exposes a **single-connection ZH↔EN auto-detection** endpoint using the same `LUNA_API_KEY` (`Authorization: Bearer`). It streams native source transcripts, bidirectional translations, and voice-cloned speech without requiring a separate Bailian ASR sidecar:

- API Docs: [Bilingual API Docs (`simultrans.lunalabs.cn/api-docs?doc=bilingual`)](https://simultrans.lunalabs.cn/api-docs?doc=bilingual)
- Standalone Python example & offline tests: [`examples/bilingual/`](../examples/bilingual/README.en.md)
- Environment variables: `LUNA_BILINGUAL_WS_URL=wss://simultrans.lunalabs.cn/v1/realtime/translate/bilingual`, `LUNA_BILINGUAL_MOD=fast` (`fast` low-latency or `slow` robust mode)
- Hotwords: The community backend accepts both `[{"source","target"}]` and `[{"zh","en"}]` entries in `LUNA_HOTWORDS` (up to 20 deduplicated pairs)
- Billing: **2×** single-direction token metering (input audio `7 tokens/s × 2`, combined translation text tokens `× 2`, combined translated speech `12.5 tokens/s × 2`; source ASR is free; `fast` and `slow` share the same rate)

When `DEMO_MODE=true` or `LUNA_API_KEY` is configured, `GET /api/config` advertises `conversationAuto` and the Web **Conversation** mode enables hands-free ZH↔EN **Auto-detect speaker** with mid-session manual lock/resume, tap-to-interrupt playback, and dual-direction archived audio replay. Other providers (OpenAI / Gemini / Bailian) and separate-microphone setups stay on manual turn-taking.

---

## Option 2: OpenAI Realtime API (Global BYOK)

Any developer with an OpenAI API key can run real-time speech-to-speech translation locally in under a minute without a GPU.

### 1. Configure `.env`

```dotenv
DEMO_MODE=false
OPENAI_API_KEY=sk-...
# Optional overrides (defaults shown below)
OPENAI_REALTIME_MODEL=gpt-realtime
OPENAI_REALTIME_VOICE=alloy
OPENAI_TRANSCRIBE_MODEL=gpt-4o-mini-transcribe
OPENAI_REALTIME_URL=wss://api.openai.com/v1/realtime
```

### 2. Start the workspace

```sh
./start.sh
# or directly with Docker Compose:
docker compose up --build -d --wait
```

When `DEMO_MODE=false` and `OPENAI_API_KEY` is set:
- The Go backend registers the `openai` provider automatically and advertises it via `GET /api/config`.
- If `LUNA_API_KEY` is empty, `defaultProvider` automatically becomes `openai`.
- If both `LUNA_API_KEY` and `OPENAI_API_KEY` are configured, users can switch providers in the Web/iOS workspace settings.

### How the OpenAI Realtime adapter works (`backend/providers/openai/`)
- **Audio resampling**: Community Web and iOS clients stream `16 kHz` mono PCM16 little-endian audio. The adapter continuously upsamples `16 kHz → 24 kHz` PCM16 (exact `3:2` ratio carrying sample state across chunk boundaries) before sending `input_audio_buffer.append`.
- **Session setup**: Connects to the GA OpenAI Realtime WebSocket endpoint (`wss://api.openai.com/v1/realtime?model=...`) with `Authorization: Bearer <OPENAI_API_KEY>` (respecting `MODEL_HTTPS_PROXY` / `HTTPS_PROXY`) and sends a `session.update` configuring `server_vad`, parallel source transcription (`gpt-4o-mini-transcribe`), and strict simultaneous-interpreter instructions.
- **Output streaming**: Emits `audio_config` at `24000 Hz`, streams `source_update`/`source_done` and `translation_update`/`translation_done` captions, and relays `24 kHz` PCM16 translated speech frames (`audio`) that are also archived as `output-<lang>.wav`.
- **Supported languages**:
  - **Source**: `zh`, `en`, `ja`, `ko`, `de`, `fr`, `ru`, `pt`, `es`, `it`, `ar`, `id`, `vi`, `th`, `tr`, `nl`, `sv`, `da`
  - **Target (text + speech)**: `zh`, `en`, `ja`, `ko`, `de`, `fr`, `ru`, `pt`, `es`, `it`, `ar`, `id`, `vi`, `th`, `ms`, `ur`, `tr`, `sw`
- **Custom gateways / Azure OpenAI**: Override `OPENAI_REALTIME_URL` with any OpenAI Realtime-compatible `wss://` endpoint.

---

## Option 3: Google Gemini Live API (Global BYOK)

Any developer with a Gemini API key can run real-time speech-to-speech translation with the `gemini-4-live-translate` model.

```dotenv
DEMO_MODE=false
GEMINI_API_KEY=...
# Optional overrides (defaults shown below)
GEMINI_LIVE_MODEL=gemini-4-live-translate
GEMINI_LIVE_VOICE=
GEMINI_LIVE_URL=wss://generativelanguage.googleapis.com/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent
```

When `DEMO_MODE=false` and `GEMINI_API_KEY` is set, the Go backend registers the `gemini` provider (label `Gemini Live`) and advertises it via `GET /api/config`. It becomes the default provider when no earlier provider (`luna`, `openai`) is ready.

### How the Gemini Live adapter works (`backend/providers/gemini/`)
- **Session setup**: Opens the `BidiGenerateContent` WebSocket (the key is sent as the `key` query parameter and is never logged or included in errors) and sends a `setup` message with `generationConfig.translationConfig.targetLanguageCode` and top-level `inputAudioTranscription` / `outputAudioTranscription`. Audio is sent only after `setupComplete`.
- **One session per target language**: Gemini translates into a single target language per session, so the relay opens one upstream session per requested target.
- **Audio**: Community clients' `16 kHz` mono PCM16 is forwarded as-is (`audio/pcm;rate=16000`, no resampling). Translated speech arrives as `24 kHz` PCM16 (`audio_config` is `24000 Hz`). On stop the adapter sends `audioStreamEnd` and drains: it waits for a short idle window (3 s), or a longer first-response grace (8 s) if audio was sent after the last finished turn, never beyond a 30 s maximum. A generation still incomplete at the maximum, or cut off by a normal close before `turnComplete`, is reported as an error rather than a clean finish. `echoTargetLanguage` is `false`, so when the input is already in the target language Gemini may stay silent (no translated audio or captions) instead of repeating it.
- **Captions**: `inputTranscription` / `outputTranscription` chunks become `source_update` / `translation_update`, and are committed as `source_done` / `translation_done` at `turnComplete` or `interrupted` (`generationComplete` does not close a segment, and an interrupted segment keeps its ID until `turnComplete` or the next generation; remaining drafts are flushed when the drain ends). A malformed JSON frame is reported as a sanitized protocol error; unknown fields are ignored.
- **Voice**: By default Gemini mirrors each speaker's voice. Set `GEMINI_LIVE_VOICE` (for example `Kore`) to use one preset voice for every speaker. Gemini Live Translate supports translation-specific system instructions at setup but not tools; this adapter currently sets none. `GEMINI_LIVE_URL` may use `ws://` only for loopback hosts because the key travels in the query string; upstream error text is scrubbed of the key before it is surfaced.
- **Languages**: Source language is auto-detected; Luna codes are mapped to BCP-47 (`zh` → `zh-Hans`, `pt` → `pt-BR`). Targets: `zh`, `en`, `ja`, `ko`, `de`, `fr`, `ru`, `pt`, `es`, `it`, `ar`, `id`, `vi`, `th`, `ms`, `ur`, `tr`, `sw`.

---

## Option 4: Alibaba Cloud Bailian (`backend/providers/aliyun/` & `qwenasr/`)

```dotenv
DEMO_MODE=false
DASHSCOPE_API_KEY=your-dashscope-key
DASHSCOPE_WORKSPACE_ID=your-workspace-id
DASHSCOPE_REGION=cn-beijing
ENABLE_BAILIAN_TRANSLATE=true
```

- Enables `qwen3.5-livetranslate-flash-realtime` for translation (`zh`, `en`, `de`, `es`, `it`, `sv`, `fr`, `nl`, `da` inputs; 18 targets, with `sw` as text-only).
- Also powers optional independent source ASR (`qwen3-asr-flash-realtime`) alongside Luna and cosine-similarity scoring (`text-embedding-v4`).

---

## Option 5: Local interpreting (experimental)

Try one speaker, one target and captions first. With demo mode off, setting any local stage URL selects the local provider exclusively. Both transcription and streaming translation are required. Invalid configuration stops startup. A failed request names the stage and never switches to a cloud model. The relay trusts the services you configure. Download weights first, review the model and voice licenses, and disconnect from the internet to verify that your servers also run offline.

**On one machine.** Start an OpenAI-compatible transcription server, for example [FunASR with SenseVoice](https://github.com/modelscope/FunASR/blob/main/docs/agent_integration.md#http-server) on CPU. The initial run downloads models.

```bash
python3 -m venv .venv
. .venv/bin/activate
python -m pip install torch torchaudio
python -m pip install funasr fastapi uvicorn python-multipart
funasr-server --host 127.0.0.1 --port 8000 --model sensevoice --device cpu
```

Start Ollama and pull `qwen2.5:3b` or use another installed model that streams chat completions over SSE. From the repository root, start the relay in a second terminal. Reserve port 8080 for the relay. Use a trusted machine and restrict access to this port.

```bash
export DEMO_MODE=false DATA_DIR="$HOME/.luna-local"
export LOCAL_STT_URL=http://127.0.0.1:8000/v1/audio/transcriptions
export LOCAL_STT_MODEL=sensevoice
export LOCAL_LLM_URL=http://127.0.0.1:11434/v1/chat/completions
export LOCAL_LLM_MODEL=qwen2.5:3b
go -C backend run .
```

In a third terminal run `npm ci` then `npm run dev --workspace web -- --host 127.0.0.1`. Open `http://127.0.0.1:5173` and sign in using the generated password in `$HOME/.luna-local/admin-password`. Use Quick Start, select Chinese to English, speak a short sentence and pause. Expect the source caption followed by incremental translations. Stop flushes the final phrase. The source menu offers `zh`, `en`, `ja`, `ko` and `yue`. Check the installed models for language support. Voice cloning and multiple targets are unsupported.

- **Speech output.** Before starting the relay, optionally set `LOCAL_TTS_URL` to the full `/v1/audio/speech` endpoint plus `LOCAL_TTS_MODEL` and `LOCAL_TTS_VOICE`. It must return raw 24 kHz mono signed 16-bit little-endian PCM for `response_format=pcm`. Set `LOCAL_TTS_LANGUAGE=en` for an English-only voice. Other targets keep captions. Leave the language unset only for a multilingual voice.
- **Timing.** The relay sends one WAV per pause (`LOCAL_SILENCE_MS` defaults to 500, range 400–700) or split (`LOCAL_MAX_SECONDS` defaults to 12, range 2–30). Speech synthesis runs in order on completed translations. For each stage (`STT`, `LLM`, `TTS`), `LOCAL_<stage>_API_KEY` is optional and `LOCAL_<stage>_TIMEOUT_MS` defaults to 30000 (1–300000).
- **Networking.** Use full HTTP(S) URLs on localhost, loopback or literal private IPs. Redirects and proxy environment variables are disabled. The [standalone recipes](local-offline-stacks.md) are separate servers. In Docker, loopback belongs to the backend container. Put reachable private IP URLs and model names in the root `.env`, then run the overlay and open `http://127.0.0.1:8088`.

```bash
docker compose -f compose.yaml -f solutions/local/compose.relay.yaml up -d --build
```

## Browser / iOS to Backend Protocol (`/ws/translate`)

1. `POST /api/community/login` exchanges the workspace password for a 12-hour HMAC-signed Bearer token.
2. `POST /api/consumer/ws/session` with `{"provider": "<id>"}` issues a 30-second one-time ticket and `sessionId`.
3. Connect to `/ws/translate` on the same origin and send the initial JSON frame:
   ```json
   {"type": "start", "sessionId": "...", "ticket": "...", "provider": "openai", "sourceLanguage": "en", "targetLanguages": ["zh"]}
   ```
4. Stream binary `16 kHz` mono PCM16 little-endian audio frames. Send `{"type": "stop"}` to flush the final segment and wait for `{"type": "state", "state": "finished"}`.
5. Each deployment allows up to 4 concurrent sessions, 30 minutes per session, up to 3 simultaneous target languages per session, and 64 MiB audio archive per direction.

For streaming internals, audio resampling details, and latency measurement methodology, see [Streaming Architecture & Latency Guide](engineering-streaming.md).

For the pure-local offline model stack research, standalone reference recipes, and hardware tiers, see [Pure-Local Offline Speech-to-Speech Stack Research](local-offline-stacks.md).
