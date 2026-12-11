# Model Benchmark Report: <Track / Dataset> (<Lang Pair>)

- **Date:** YYYY-MM-DD
- **Contributor:** @your-github-handle
- **Luna Translator version / commit:** `v0.3.2` (or commit SHA)
- **Dataset & Subset:** e.g. `FLEURS (test, 50 clips)` / `RealSI (zh2en, tech+finance)` / `Custom`
- **Language Pair(s):** e.g. `zh → en`, `en → zh`, `zh → yue`
- **Network / Region:** e.g. Tokyo / Singapore / Mainland China / US-West

## 1. Provider Configurations

> Never include API keys or secrets.

| Provider | Model ID | VAD / Hotwords / Voice Config |
|---|---|---|
| **Luna Public API** | `LUNA_API_KEY` | `LUNA_ENABLE_VAD=false`, hotwords: yes/no |
| **OpenAI Realtime API** | `gpt-realtime` | `OPENAI_REALTIME_VOICE=alloy` |
| **Google Gemini Live API** | `gemini-4-live-translate` | `GEMINI_LIVE_VOICE=default` |
| **Qwen LiveTranslate** | `qwen3.5-livetranslate-flash-realtime` | region: `cn-beijing` |

## 2. Quantitative Results

| Provider | Clips / Duration | TTFT (P50 / P90) | TTFA (P50 / P90) | Quality Score (BLEU / COMET / Judge) | Term Hit Rate | Est. Cost / Min |
|---|---|---|---|---|---|---|
| **Luna Public API** | | ms / ms | ms / ms | | % | $ |
| **OpenAI Realtime API** | | ms / ms | ms / ms | | % | $ |
| **Google Gemini Live API** | | ms / ms | ms / ms | | % | $ |
| **Qwen LiveTranslate** | | ms / ms | ms / ms | | % | $ |

## 3. Side-by-Side Sample Outputs (Optional)

> Pick 1–2 representative utterances (e.g., dense technical terms, fast speech, or code-switching).

- **Source transcript:** ...
- **Reference translation:** ...
- **Luna Public API:** ...
- **OpenAI Realtime API:** ...
- **Google Gemini Live API:** ...
- **Qwen LiveTranslate:** ...

## 4. Qualitative Observations & Trade-offs

- **Latency & responsiveness:** ...
- **Accuracy, omissions & hallucinations:** ...
- **TTS voice naturalness & fluency:** ...
- **Streaming stability (flicker / long turns / stop drain):** ...
- **Overall takeaway (which provider fits which scenario):** ...
