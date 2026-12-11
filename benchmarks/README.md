# Simultaneous Interpretation Model Benchmarks & Evaluation Framework

[简体中文](README.zh-CN.md) · **English**

Luna Translator connects multiple real-time speech-to-speech simultaneous interpreting providers behind one unified Go streaming relay (`/ws/translate`):

- **[Luna Public API](https://simultrans.lunalabs.cn/api-docs)** — Dedicated simultaneous interpreting (**14 input / 19 output languages**, Cantonese `yue` audio, structured terminology hotwords, optional VAD)
- **OpenAI Realtime API** (`gpt-realtime`, BYOK)
- **Google Gemini Live API** (`gemini-4-live-translate`, BYOK)
- **Alibaba Cloud Model Studio Qwen LiveTranslate** (`qwen3.5-livetranslate-flash-realtime`)
- **Custom / Local Open-Source Pipelines** (e.g., Whisper / SenseVoice + local LLM + Kokoro / Piper TTS, see [#46](https://github.com/VUILabsAI/Luna-Translator/issues/46))

This directory defines an **open, reproducible benchmark framework** so developers, researchers, and end-users can compare simultaneous interpreting models side-by-side on identical `16 kHz` audio streams across standard public benchmarks (**FLEURS**, **RealSI**, **CoVoST 2 / MuST-C**) and real-world community test sets.

- **Submit a benchmark report (structured form):** [New Model Benchmark Report](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml)
- **Open benchmark & dataset hub:** [Issue #90](https://github.com/VUILabsAI/Luna-Translator/issues/90)
- **Discuss results, subjective listening impressions & polls:** [GitHub Discussions](https://github.com/VUILabsAI/Luna-Translator/discussions)

---

## 1. Benchmark Tracks (Standard Public Datasets + Real-World Scenarios)

To evaluate both **multilingual breadth** and **real-world live simultaneous interpreting pressure**, benchmarks are organized into 4 complementary tracks:

| Track | Dataset / Source | Audio Style & Length | Language Scope | Primary Focus |
|---|---|---|---|---|
| **Track 1 — Multilingual Breadth** | **[Google FLEURS](https://huggingface.co/datasets/google/fleurs)** ([paper: arXiv:2205.12446](https://arxiv.org/abs/2205.12446), CC-BY-4.0) | Clean read parallel speech (`16 kHz`, ~5–15 s utterances) | 102 languages (directly covers Luna's 14 input / 19 output matrix incl. `zh`, `en`, `ja`, `ko`, `de`, `fr`, `es`, `yue`) | Cross-lingual accuracy, accent robustness, baseline `TTFT` / `TTFA`, fast reproducible regression checks |
| **Track 2 — Real-World Simultaneous Interpreting** | **[RealSI](https://github.com/byteresearchcla/RealSI)** ([paper: arXiv:2407.14718](https://arxiv.org/abs/2407.14718)) | **Continuous 3–7 min** spontaneous & unprepared speeches across 10 real-world domains (Tech, Finance, Law, Healthcare, Education, etc.) | `zh → en` & `en → zh` | **Gold standard for live interpreting**: latency-vs-fidelity trade-off (`StreamLAAL`), long-form streaming stability, omission/hallucination rate, pause handling |
| **Track 3 — Lectures & Diverse Speakers** | **[CoVoST 2](https://github.com/facebookresearch/covost)** / **MuST-C** / **CVSS** | Diverse crowd-sourced speakers (CoVoST 2), TED lectures (MuST-C), speech-to-speech pairs (CVSS) | `21 → en`, `en → 15`, TED talks | Long-form lecture coherence, multi-speaker accent generalization, speech-to-speech audio fidelity |
| **Track 4 — Community Real-World Stress Tests** | `benchmarks/datasets/<name>/` (incl. built-in [`solutions/classroom/sample-zh.wav`](../solutions/classroom/sample-zh.wav)) | 15–120 s real-world clips (open-licensed or synthetic) | Any pair, esp. **Chinese–English code-switching**, **Cantonese (`yue`)**, **domain hotwords** | Terminology/hotword hit rate (`LUNA_HOTWORDS`), noisy meetings, fast technical talks, final-utterance preservation on stop |

> **Licensing note:** Do **not** commit copyrighted third-party dataset audio (such as full FLEURS or RealSI audio archives) directly into this repository. Instead, commit only the lightweight metadata / subset IDs, evaluation scripts/configs, and Markdown/JSON benchmark reports under `benchmarks/results/`, referencing official upstream download instructions. Only small open-licensed (`CC0` / `CC-BY-4.0`) or synthetic custom clips may be committed under `benchmarks/datasets/`.

---

## 2. Unified Evaluation Dimensions

Every benchmark submission should measure as many of the following dimensions as practical, clearly distinguishing **measured numbers** from **subjective notes**:

| Category | Metric | Definition & Measurement Notes |
|---|---|---|
| **Latency** | **TTFT (ms, P50 / P90)** | Time from speech onset (first non-silent PCM frame) to first meaningful translated caption delta |
| **Latency** | **TTFA (ms, P50 / P90)** | Time from speech onset to first non-silent translated TTS audio chunk |
| **Latency (Long-Form)** | **StreamLAAL / AL (s)** | Simultaneous lagging metric on continuous 3–7 min streams (especially for **RealSI**) |
| **Translation Fidelity** | **BLEU / chrF++ / COMET / LLM-Judge** | Semantic accuracy against reference transcripts/translations (state exact scorer version or judge prompt) |
| **Interpreting Quality** | **Omission & Hallucination Rate** | Dropped clauses, invented content, or premature sentence cut-offs |
| **Terminology** | **Hotword Hit Rate (%)** | Exact hit rate on proper nouns, acronyms, and domain jargon (e.g., `LUNA_HOTWORDS` on vs. off) |
| **Speech & Streaming** | **Audio Naturalness / Flicker / Stop Drain** | TTS pronunciation & prosody (incl. Cantonese `yue`), subtitle flicker/revisions, final utterance preservation on Stop |
| **Cost** | **Est. Cost per Minute (USD)** | Provider token/audio billing normalized to USD per minute of input audio |

---

## 3. Fair Reproduction Protocol (Byte-Identical Input)

To ensure apples-to-apples comparisons across providers:

1. **Use the exact same input audio**: Uncompressed **`16 kHz`, 16-bit signed little-endian mono PCM WAV** (matching Luna's uniform `/ws/translate` wire format documented in [`docs/engineering-streaming.md`](../docs/engineering-streaming.md)).
2. **Stream at real-time speed (`1.0x`)**: Replay the WAV file through Luna Translator's Web workspace (or automated CLI runner — planned in Phase B) so every provider experiences realistic streaming cadence rather than offline batch upload.
3. **Record exact configuration**: Always log provider, model ID, VAD setting (`LUNA_ENABLE_VAD`, `server_vad`), hotwords list, network region, and test date.
4. **Never commit secrets**: Strip `LUNA_API_KEY`, `OPENAI_API_KEY`, `GEMINI_API_KEY`, and `DASHSCOPE_API_KEY` from all logs, configs, and PRs.

---

## 4. Community Leaderboard (Baseline & Open Submissions)

> **Status:** Framework live — community submissions are now open! Use the [Model Benchmark Form](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml) or open a PR adding a report under `benchmarks/results/` to be listed below.

### Track 1: Google FLEURS (Multilingual Parallel Speech)

| Provider | Model / Config | Subset & Lang Pair | TTFT (P50/P90) | TTFA (P50/P90) | Quality (BLEU / COMET / Judge) | Report |
|---|---|---|---|---|---|---|
| **Luna Public API** | `LUNA_API_KEY` | `fleurs-test` (`zh → en`, `en → zh`, `zh → yue`, `en → ja/de`) | *Pending baseline* | *Pending baseline* | *Pending baseline* | [Submit →](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml) |
| **OpenAI Realtime API** | `gpt-realtime` | `fleurs-test` (`zh → en`, `en → zh`) | *Pending baseline* | *Pending baseline* | *Pending baseline* | [Submit →](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml) |
| **Google Gemini Live API** | `gemini-4-live-translate` | `fleurs-test` (`zh → en`, `en → zh`) | *Pending baseline* | *Pending baseline* | *Pending baseline* | [Submit →](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml) |
| **Qwen LiveTranslate** | `qwen3.5-livetranslate-flash-realtime` | `fleurs-test` (`zh → en`, `en → zh`) | *Pending baseline* | *Pending baseline* | *Pending baseline* | [Submit →](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml) |

### Track 2: RealSI (3–7 Min Continuous Simultaneous Interpreting)

| Provider | Model / Config | Split & Direction | StreamLAAL / TTFT | TTFA | Fidelity / Omission Notes | Cost / Min | Report |
|---|---|---|---|---|---|---|---|
| **Luna Public API** | `LUNA_API_KEY` | `RealSI` (`zh2en` / `en2zh`) | *Pending baseline* | *Pending baseline* | *Pending baseline* | *TBD* | [Submit →](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml) |
| **OpenAI Realtime API** | `gpt-realtime` | `RealSI` (`zh2en` / `en2zh`) | *Pending baseline* | *Pending baseline* | *Pending baseline* | *TBD* | [Submit →](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml) |
| **Google Gemini Live API** | `gemini-4-live-translate` | `RealSI` (`zh2en` / `en2zh`) | *Pending baseline* | *Pending baseline* | *Pending baseline* | *TBD* | [Submit →](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml) |
| **Qwen LiveTranslate** | `qwen3.5-livetranslate-flash-realtime` | `RealSI` (`zh2en` / `en2zh`) | *Pending baseline* | *Pending baseline* | *Pending baseline* | *TBD* | [Submit →](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml) |

### Track 4: Built-in Classroom & Custom Real-World Reference

| Provider | Model / Config | Clip & Lang Pair | Input → Output Audio | Key Observations | Source |
|---|---|---|---|---|---|
| **Luna Public API (v3)** | Mainland China v3 (`X-API-Key`) | [`solutions/classroom/sample-zh.wav`](../solutions/classroom/sample-zh.wav) (`zh → en`) | `13.81 s → 15.03 s` | Real verified end-to-end text & synthesized English speech; non-empty WAV & transcript archived | [Validation record](../solutions/classroom/validation.md#live-v3-validation) |

---

## 5. Dataset & Result Directory Convention

To prepare for automated benchmark tooling (Phase B), please follow this standard directory layout when contributing custom datasets or benchmark reports via PR:

```text
benchmarks/
├── README.md                      # This guide & leaderboard
├── README.zh-CN.md                # Simplified Chinese guide & leaderboard
├── templates/
│   └── result-template.md         # Markdown submission template
├── datasets/
│   └── <dataset-name>/            # Small open-licensed custom sets (CC0 / CC-BY-4.0)
│       ├── README.md              # Domain, recording setup, license
│       ├── manifest.jsonl         # Clip metadata (schema below)
│       └── audio/                 # 16 kHz 16-bit mono PCM WAV clips
└── results/
    └── YYYY-MM-DD-<track>-<tag>.md  # Community benchmark report
```

### Standard `manifest.jsonl` Schema

```json
{
  "id": "fleurs_zh_en_001",
  "dataset": "fleurs",
  "audio_path": "audio/clip_001.wav",
  "duration_sec": 12.4,
  "source_lang": "zh",
  "target_langs": ["en", "ja", "yue"],
  "domain": "general",
  "hotwords": [{"source": "同声传译", "target": "simultaneous interpretation"}],
  "transcript": "大家好，今天我们来测试实时同声传译模型的延迟与准确度。",
  "reference_translations": {
    "en": "Hello everyone, today we are benchmarking the latency and accuracy of real-time simultaneous interpretation models."
  },
  "license": "CC-BY-4.0"
}
```

---

## 6. How to Contribute

1. **Quick submission (no Git required):** Fill out the [Model Benchmark Report Form](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml) or post listening impressions in [GitHub Discussions](https://github.com/VUILabsAI/Luna-Translator/discussions).
2. **PR submission (for leaderboard inclusion):** Copy [`benchmarks/templates/result-template.md`](templates/result-template.md) to `benchmarks/results/YYYY-MM-DD-<track>-<short-name>.md`, fill in your results, and open a Pull Request referencing `#90`.
3. **Phase B (Coming Next):** An automated one-command multi-provider benchmark runner that streams a `manifest.jsonl` or WAV through `/ws/translate` across all configured providers in `.env`, measures exact `TTFT`/`TTFA` timestamps, and outputs a ready-to-paste Markdown leaderboard table.
