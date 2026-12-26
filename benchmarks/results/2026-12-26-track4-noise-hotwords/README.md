# Track 4 Community Stress Benchmark: Acoustic Noise Robustness & Hotword Ablation (Luna vs. Gemini Live)

- **Date:** 2026-12-26
- **Track:** Track 4 (Community Real-World Stress Scenarios — Acoustic Noise + `LUNA_HOTWORDS` Ablation)
- **Luna Translator Commit:** `7cd1d33` (includes PR `#149` Gemini drain fix and PR `#180` session latency telemetry & opt-in caption stabilizer)
- **Pacing & Audio Contract:** `1.0x` real-time streaming over `/ws/translate`, `16 kHz` 16-bit mono PCM WAV, `100 ms` chunks (`3200 B`), followed by `1.2 s` trailing zero-PCM + `stop`.
- **Region / Environment:** Local Go community relay on Windows 11 x64 (`Go 1.26.11`, `CAPTION_STABILIZER_ENABLED=true`).

---

## 1. Acoustic Noise Robustness (`zh -> en`, `solutions/classroom/sample-zh.wav`)

We streamed the repository's built-in 13.81s Mandarin sample (`clean_zh`) and two deterministic additive white-noise variants (`noisy_10db` at 10 dB SNR, `noisy_5db` at 5 dB SNR, `seed=42`) to both **Luna Public API** and **Google Gemini Live API (`gemini-4-live-translate`)**.

| Clip | Provider | Completed | TTFT (ms) | TTFA (ms) | Stop→Finish (ms) | Caption Flicker | LLM-Judge (Acc / Flu, 1–5) | Hallucination |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| `clean_zh` | **Luna** | ✅ PASS | 4,314 | 5,974 | 3,607 | 0.0% | **5 / 5** | No |
| `noisy_10db` | **Luna** | ✅ PASS | 5,590 | 9,206 | 4,238 | 0.0% | **5 / 5** | No |
| `noisy_5db` | **Luna** | ✅ PASS | 4,252 | 6,016 | 3,223 | 0.0% | **2 / 3** | Yes |
| `clean_zh` | **Gemini Live** | ✅ PASS | **2,130** | **2,207** | 5,994 | 0.0% | **3 / 2** | No |
| `noisy_10db` | **Gemini Live** | ✅ PASS | 8,822 | 4,704 | 6,000 | 0.0% | **1 / 1** | Yes |
| `noisy_5db` | **Gemini Live** | ✅ PASS | **1,969** | **1,995** | 5,980 | 0.0% | **2 / 2** | Yes |

### Key Observations
1. **PR `#149` Regression Verified (`#139`):** Before `#149`, all 3 Gemini Live runs failed at `t_stop + 30s` (`drainMaxTimeout`). On `7cd1d33`, all 3 Gemini Live runs complete cleanly in `5,980–6,000 ms` after `stop`.
2. **Latency vs. Noise-Robustness Trade-off:**
   - **Gemini Live** delivers ~2x faster first-audio (`TTFA ~2.0–2.2s` on clean/5dB), but degrades sharply under Mandarin noise (semantic hallucination at 10 dB / 5 dB).
   - **Luna Public API** maintains near-zero degradation through `10 dB` SNR (`5/5` accuracy & fluency, 100% tail-sentence retention), showing its degradation knee only at `5 dB` heavy noise.
3. **LLM-as-a-Judge Note:** Scored with `deepseek-chat` using a fixed 1–5 Rubric anchored strictly to the ground-truth `source` and `reference` (avoiding ASR self-contamination). Official `xCOMET` / `MetricX-24` scores can be computed directly on the included `predictions.jsonl` by GPU-equipped contributors.

---

## 2. Controlled `LUNA_HOTWORDS` Ablation (`en -> zh`, Luna Public API)

On a 16 kHz English technical clip containing domain terms (`StepFun`, `MemMark`, `OpLog`), toggling `LUNA_HOTWORDS` cleanly raised hotword hit rate from **0% (0/3)** to **100% (3/3)** without degrading fast-speech or numerical accuracy:

| Condition | `LUNA_HOTWORDS` | Hotword Hit Rate | Output Excerpt |
| :--- | :--- | :---: | :--- |
| Baseline (OFF) | *(empty)* | **0% (0/3)** | `今天我们对深度模型的并行解释能力进行了基准测试...MEMMark和OpLog...` |
| Treatment (ON) | `StepFun→阶跃星辰`, `MemMark→记忆水印`, `OpLog→操作日志` | **100% (3/3)** | `今天，我们对阶跃星辰的并行解释能力进行了基准测试，并通过记忆水印和操作日志验证来确保低延迟。` |

---

## 3. Reproducibility & Artifacts
- `config.json` — sanitized run parameters (no keys or passwords)
- `dataset-manifest.jsonl` — exact clip metadata, source transcript, and reference translation
- `raw-events.jsonl` — full millisecond-level `/ws/translate` streaming event logs
- `predictions.jsonl` — raw model hypotheses compatible with `xCOMET` / `MetricX-24`
- `scores-llm-judge-deepseek.jsonl` — auxiliary LLM-as-a-Judge rubric scores
- `summary.json` — machine-readable summary metrics
