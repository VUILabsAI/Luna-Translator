# Pure-Local Offline Speech-to-Speech Stack Research & Latency Plan

**Tracking issue:** [#144](https://github.com/VUILabsAI/Luna-Translator/issues/144) · **English**

This is the research note for running Luna Translator fully offline. It covers candidate local stacks, hardware tiers, streaming segmentation trade-offs, and the reproducible evaluation protocol that reuses [`benchmarks/`](../benchmarks/README.md) (`FLEURS`, `RealSI`, `TTFT`, `TTFA`, `StreamLAAL`, `xCOMET`, `MetricX-24`).

## 1. Scope and Integration Boundary

The Go provider adapter that connects Luna's relay to local endpoints (`LOCAL_STT_URL`, `LOCAL_LLM_URL`, `LOCAL_TTS_URL`) is tracked separately in [#46](https://github.com/VUILabsAI/Luna-Translator/issues/46). This issue only evaluates model choices, serving runtimes, hardware recipes, and measurement methodology.

The reference recipes under [`solutions/local/`](../solutions/local/) start **standalone local model servers** on loopback (`127.0.0.1`). They deliberately do **not** pass any unsupported variables to the Luna backend, and they do not pretend to complete the #46 adapter. Until #46 lands, they can be smoke-tested directly with the OpenAI-compatible endpoints listed below.

## 2. Why Simultaneous Interpreting Is Harder Than Turn-Based Voice Chat

1. **Streaming partial output:** Waiting for VAD end-of-utterance adds multi-second lag. Captions and audio need incremental commits while speech is still active.
2. **Latency budget:** Target end-to-end **TTFT <= 1.0 s** for captions and **TTFA <= 1.5 to 2.0 s** for translated speech on consumer hardware.
3. **Resource contention:** ASR, MT/LLM, and TTS running concurrently on one laptop or GPU can hit VRAM OOM or thermal throttling during 30 to 60 minute meetings.

## 3. Candidate Architectures

### Track A: Modular Cascaded Pipeline (Streaming ASR -> Translation LLM/MT -> Streaming TTS)

Best fit for #46 because every stage can be exposed as an OpenAI-compatible HTTP/WebSocket endpoint and mixed per hardware tier.

| Stage | Candidates | Questions to benchmark |
|---|---|---|
| **Streaming ASR** | `faster-whisper` (`large-v3-turbo`, `distil-whisper`), `whisper.cpp`, `SenseVoice`, `Sherpa-ONNX` (Paraformer / Zipformer), `Moonshine` | Chunking strategy (LocalAgreement / SimulStreaming), multilingual language-ID accuracy, CPU vs GPU latency, partial stability |
| **Translation** | Quantized 3B to 8B LLMs (`Qwen2.5`, `Qwen3`, `Gemma`) on `llama.cpp`, `Ollama`, `MLX`, `vLLM`; dedicated MT models | Prefix stability (low caption flicker), output tok/s, glossary/hotword prompting, sentence segmentation |
| **Streaming TTS** | `Kokoro-82M`, `Piper`, `Qwen3-TTS`, `CosyVoice`, `Chatterbox` | First-audio-chunk latency (TTFA), artifacts at sentence chunk boundaries, optional zero-shot voice cloning vs fixed low-latency voices |

Practical baseline choices:

- **Lowest-friction quality/latency balance:** `faster-whisper` (`large-v3-turbo` on GPU, `small`/`base` on CPU) + `Qwen2.5-3B-Instruct` Q4_K_M on `llama.cpp` + `Kokoro-82M`.
- **Smallest CPU footprint:** `Sherpa-ONNX` streaming ASR (or `faster-whisper-small` int8) + `Qwen2.5-1.5B-Instruct` Q4_K_M + `Kokoro` or `Piper`.
- **Best language coverage for European directions:** keep a multilingual ASR model; benchmark `SenseVoice` mainly for ZH/EN because its supported language set is narrower.

### Track B: Native End-to-End Local Audio / Omni Models

Single-model speech-to-speech pipelines can remove cascading latency and preserve prosody, but local serving is currently much heavier.

- Candidates: `Qwen2.5-Omni` / `Qwen3-Omni`, `Step-Audio`, `GLM-4-Voice`, and other open speech-to-speech models.
- Questions: minimum VRAM or unified memory footprint, full-duplex or chunked streaming output support, language coverage, and simultaneous-interpreting quality vs Track A.
- Working assumption: treat Track B as viable only when it fits within the same 16 GB Tier 1/Tier 2 memory envelope as Track A; otherwise Track A is the recommended default.

## 4. Target Hardware Tiers and Reference Recipes

The recipes below are reference starting points, not validated latency claims. Pin container image digests and model revisions before publishing an official benchmark submission.

### Tier 1: Apple Silicon Mac (16 to 32 GB Unified Memory, MLX / Metal)

Docker on macOS does not expose Metal GPU acceleration to Linux containers, so run the model servers natively with MLX. This also pairs with the native macOS ScreenCaptureKit client.

Suggested stack: `mlx-lm` for the translation LLM and `mlx-audio` for ASR/TTS endpoints.

```sh
# Terminal 1: OpenAI-compatible LLM on 127.0.0.1:8080
uvx --from mlx-lm mlx_lm.server \
  --model mlx-community/Qwen2.5-3B-Instruct-4bit \
  --host 127.0.0.1 --port 8080

# Terminal 2: local ASR/TTS server on 127.0.0.1:8000
uvx --from mlx-audio mlx_audio.server --host 127.0.0.1 --port 8000
```

Use `mlx-community/whisper-large-v3-turbo` for ASR and `mlx-community/Kokoro-82M-bf16` for TTS when using the MLX audio server. If `mlx_audio.server` is not available in the installed release, fall back to `whisper.cpp` (Metal build) for ASR and a native Kokoro or Piper process for TTS, keeping the same loopback endpoint contract.

### Tier 2: Consumer NVIDIA GPU (8 to 16 GB VRAM, Docker + CUDA)

Use [`solutions/local/compose.nvidia.yaml`](../solutions/local/compose.nvidia.yaml). It starts three loopback-only services:

| Service | Endpoint | Default model |
|---|---|---|
| ASR | `http://127.0.0.1:8000/v1/audio/transcriptions` | `faster-whisper-large-v3-turbo` via Speaches |
| LLM | `http://127.0.0.1:8080/v1/chat/completions` | `Qwen2.5-3B-Instruct` Q4_K_M via `llama.cpp` |
| TTS | `http://127.0.0.1:8880/v1/audio/speech` | `Kokoro-82M` via `kokoro-fastapi` |

Download the GGUF model once, then start the stack:

```sh
mkdir -p solutions/local/models
curl -L -o solutions/local/models/qwen2.5-3b-instruct-q4_k_m.gguf \
  https://huggingface.co/bartowski/Qwen2.5-3B-Instruct-GGUF/resolve/main/Qwen2.5-3B-Instruct-Q4_K_M.gguf

docker compose -f solutions/local/compose.nvidia.yaml up -d --wait
```

Approximate memory budget: ASR ~1.5 to 2 GB, LLM weights + KV cache ~3 to 4 GB, TTS ~0.5 GB, plus CUDA context overhead. An 8 GB card is tight; reduce ASR to a smaller model or run stages sequentially if VRAM is exhausted.

### Tier 3: CPU-Only Homelab (8 to 16 GB RAM, no GPU)

Use [`solutions/local/compose.cpu.yaml`](../solutions/local/compose.cpu.yaml). Defaults are `faster-whisper-small` int8, `Qwen2.5-1.5B-Instruct` Q4_K_M, and Kokoro CPU on the same loopback ports as Tier 2.

```sh
mkdir -p solutions/local/models
curl -L -o solutions/local/models/qwen2.5-1.5b-instruct-q4_k_m.gguf \
  https://huggingface.co/bartowski/Qwen2.5-1.5B-Instruct-GGUF/resolve/main/Qwen2.5-1.5B-Instruct-Q4_K_M.gguf

docker compose -f solutions/local/compose.cpu.yaml up -d --wait
```

CPU-only is the latency hardest tier. Expect caption (TTFT) targets to be reachable with short chunks and a small LLM, while translated-speech (TTFA) targets depend heavily on TTS speed; Piper is the fallback if Kokoro CPU TTFA is too high on a specific machine.

### Local Endpoint Smoke Checks

These calls verify the standalone services before any Luna adapter exists:

```sh
# LLM
curl -fsS http://127.0.0.1:8080/v1/models
curl -fsS http://127.0.0.1:8080/v1/chat/completions \
  -H 'Content-Type: application/json' \
  -d '{"model":"local","messages":[{"role":"user","content":"Translate to English: 大家好"}],"max_tokens":32}'

# ASR (any 16 kHz mono WAV)
curl -fsS http://127.0.0.1:8000/v1/audio/transcriptions \
  -F model=Systran/faster-whisper-small \
  -F file=@solutions/classroom/sample-zh.wav

# TTS
curl -fsS http://127.0.0.1:8880/v1/audio/speech \
  -H 'Content-Type: application/json' \
  -d '{"model":"kokoro","input":"Hello from the local test.","voice":"af_heart","response_format":"wav"}' \
  -o /tmp/local-tts.wav
```

Adjust ASR model names to the active compose file. The first request can be slow while models download into the named cache volumes.

## 5. Streaming Segmentation Notes to Benchmark

Track these knobs with identical audio so streaming quality and latency stay comparable:

- **LocalAgreement / SimulStreaming commit rules:** emit only the stable prefix agreed by consecutive ASR hypotheses to reduce caption flicker; measure revision rate alongside TTFT.
- **VAD and endpoint threshold:** use short silence windows for turn changes but do not wait for full-utterance VAD end before starting translation. Compare relay `MAX_SEGMENT_SECONDS` behavior as a ceiling for continuous audio.
- **Sentence-boundary TTS flushing:** start TTS at clause or sentence boundaries instead of waiting for paragraph completion; measure TTFA and listening artifacts at boundaries.
- **Prefix stability:** compare rewriting partial captions vs incremental append-only updates; report flicker or edit distance per segment.
- **Glossary prompting:** verify hotword handling in the local LLM prompt and report hit rate separately from general translation quality.

### Track A caption stability

How much of a caption changes on screen as a speaker continues? Four models translated the same 18 partial captions from four short English passages into Chinese (ZH) and Spanish (ES). Each caption was translated independently. Excluding the first caption of each passage left 14 updates per model and language.

| Model (Q4_K_M) | ZH rewrites | ZH text removed | ES rewrites | ES text removed |
|---|---:|---:|---:|---:|
| Qwen2.5 3B Instruct | 10/14 | 52% | 9/14 | 44% |
| Qwen3 4B, thinking off | 10/14 | 25% | 5/14 | 22% |
| Gemma 3 4B IT | 10/14 | 26% | 5/14 | 6% |
| HY-MT1.5 1.8B | 11/14 | 55% | 5/14 | 7% |

A **rewrite** erases text already on screen. **Text removed** is the share of previously displayed characters erased across all 14 updates. The [count](https://github.com/aditi-p31/quantcheck/blob/8adb3d6897d3e181434157146a9895f3014a5a46/docs/flicker.md) excludes trailing punctuation from each previous caption.

**Check meaning and glossary use separately.** Qwen2.5 never rewrote the Spanish contract captions, yet it translated [“unless”](https://github.com/aditi-p31/quantcheck/blob/8adb3d6897d3e181434157146a9895f3014a5a46/examples/captions/growing.jsonl#L11-L14) as [“si” (“if”)](https://github.com/aditi-p31/quantcheck/blob/8adb3d6897d3e181434157146a9895f3014a5a46/examples/captions/answers.txt#L57-L60) and kept that error to the end. In Chinese, Gemma added the glossary term [“登机口” (boarding gate)](https://github.com/aditi-p31/quantcheck/blob/8adb3d6897d3e181434157146a9895f3014a5a46/examples/captions/answers.txt#L144-L148) to a headset announcement.

**The prompt matters.** All four models received the same instructions for a given caption and language. With [Tencent’s prompt format](https://github.com/aditi-p31/quantcheck/blob/8adb3d6897d3e181434157146a9895f3014a5a46/examples/captions/answers.txt#L267-L307), HY-MT rewrote 14 of 14 Chinese updates (54% text removed) and 11 of 14 Spanish updates (28%).

To try the Chinese captions, put `llama-server` from [llama.cpp](https://github.com/ggml-org/llama.cpp) on your `PATH`. Use a fresh Python environment and replace `model.gguf` with your model’s path. For Qwen3, use the [thinking-off setup](https://github.com/aditi-p31/quantcheck/tree/8adb3d6897d3e181434157146a9895f3014a5a46/examples/captions#run-it-yourself) instead.

```sh
python -m pip install llm-quantcheck==3.12.0
curl -fsSLO https://raw.githubusercontent.com/aditi-p31/quantcheck/8adb3d6897d3e181434157146a9895f3014a5a46/examples/captions/growing-zh.jsonl
quantcheck quick --gguf model.gguf --tasks growing-zh.jsonl --out-dir captions
quantcheck flicker captions --tasks growing-zh.jsonl --show-answers
```

The test ran on one 16 GB M2 Mac with llama.cpp b10434 at temperature 0, outside Luna’s audio pipeline. See the [QuantCheck examples for Spanish inputs and saved translations](https://github.com/aditi-p31/quantcheck/tree/8adb3d6897d3e181434157146a9895f3014a5a46/examples/captions) and [translation latency and memory measurements in #144](https://github.com/VUILabsAI/Luna-Translator/issues/144#issuecomment-8143653258).

## 6. Evaluation Protocol Aligned with `benchmarks/`

All stacks should use the existing benchmark framework in [`benchmarks/`](../benchmarks/README.md):

1. **Datasets:** `FLEURS` (ZH-EN plus European directions) and `RealSI` (3 to 7 minute continuous talks).
2. **Input format:** byte-identical `16 kHz`, 16-bit signed little-endian mono PCM WAV, streamed at real-time speed (`1.0x`).
3. **Metrics:** TTFT (P50/P90), TTFA (P50/P90), `StreamLAAL`, `xCOMET`, `MetricX-24`, hotword hit rate, peak RAM/VRAM, and sustained 15-minute stability.
4. **Artifacts:** store `config.json` (runtime versions, model IDs, quantization, image digests, chunking/VAD settings), `dataset-manifest.jsonl`, `raw-events.jsonl`, `predictions.jsonl`, raw `xCOMET` / `MetricX-24` outputs with digests, and `summary.json`.
5. **Resource sampling:** log peak VRAM/RSS during the 15-minute soak and record any thermal throttling or OOM restarts.
6. **Integration:** after #46 merges, run the same clips through the Luna relay with `benchmarks/scripts/run-benchmark.mjs` and submit bundles under `benchmarks/results/YYYY-MM-DD-<track>-<tag>/`.

## 7. Validation Status and Open Items

- Standalone compose files and endpoint contracts in this repository have been syntax-checked and reviewed for scope, but this run did not execute model inference on target hardware.
- The #46 adapter does not exist on this branch, so end-to-end Luna relay latency for these local stacks remains unmeasured here.
- Community contributors with Apple Silicon, consumer NVIDIA, or CPU-only hardware can help by running the reference recipes and submitting the artifact bundle described in [`benchmarks/README.md`](../benchmarks/README.md#6-mandatory-artifact-bundle--directory-convention).
