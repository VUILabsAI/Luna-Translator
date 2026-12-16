# Luna Translator benchmarks

**English** · [简体中文](README.zh-CN.md) · [Project home](../README.md)

On RealSI long talks, LunaLT ranked second only to Qwen3.8-LiveTranslate in translation quality (XCOMET) in both directions, with **the lowest text lag** of all systems tested. LunaLT’s text lag was **79.6% lower for Chinese to English** and **66.0% lower for English to Chinese** than Qwen3.8-LiveTranslate’s. LunaLT also had the lowest text lag in **all 15 directions** in the multilingual FLEURS comparison.

[RealSI](#realsi) · [FLEURS](#fleurs) · [ACL 60/60](#acl-6060)

**Bold** marks the best result. ↑ Higher is better. ↓ Lower is better. XCOMET and MetricX measure translation quality. LAAL measures average text lag. All times are in seconds.

## RealSI

### Translation quality and latency on long talks

| System | ZH → EN<br>XCOMET ↑ | ZH → EN<br>MetricX ↓ | ZH → EN<br>LAAL ↓ | EN → ZH<br>XCOMET ↑ | EN → ZH<br>MetricX ↓ | EN → ZH<br>LAAL ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| LunaLT | 90.9 | **2.94** | **2.07** | 82.4 | 2.47 | **1.87** |
| Qwen3.8-LiveTranslate | **91.3** | 3.46 | 10.15 | **83.0** | **2.44** | 5.50 |
| Doubao SI 2.0 | 85.8 | 4.60 | 3.56 | 81.8 | 3.07 | 3.50 |
| Gemini Live Translate | 82.7 | 7.12 | 2.94 | 76.9 | 3.90 | 2.61 |
| GPT-Realtime-Translate | 84.5 | 4.62 | 4.28 | 67.2 | 3.97 | 5.20 |
| Hy-SimulMT (Interleave) | 86.5 | 5.40 | 2.21 | 78.4 | 3.58 | 2.21 |

<details>
<summary>Speech translation quality and voice similarity</summary>

| System | ZH → EN<br>Voice similarity ↑ | ZH → EN<br>ASR-XCOMET ↑ | EN → ZH<br>Voice similarity ↑ | EN → ZH<br>ASR-XCOMET ↑ |
| --- | ---: | ---: | ---: | ---: |
| LunaLT | **54.3** | 88.2 | **40.9** | 80.1 |
| Qwen3.8-LiveTranslate | 29.6 | **89.6** | 22.7 | **81.9** |
| Gemini 3.5 Live Translate | 10.3 | 82.9 | 13.4 | 76.5 |

</details>

## FLEURS

### Chinese–English translation quality and latency

| Direction | System | XCOMET ↑ | MetricX ↓ | LAAL ↓ | First text ↓ |
| --- | --- | ---: | ---: | ---: | ---: |
| ZH → EN | LunaLT | 90.68 | 2.35 | **1.57** | **3.40** |
|  | Qwen3.8-LiveTranslate | **91.69** | 2.41 | 2.72 | 4.94 |
|  | Gemini 3.5 Live Translate | 79.56 | 5.17 | 2.73 | 4.97 |
|  | Hy-SimulMT (Interleave) | 91.12 | **2.29** | 2.05 | 4.12 |
| EN → ZH | LunaLT | **88.19** | **2.38** | **1.62** | **2.73** |
|  | Qwen3.8-LiveTranslate | 87.30 | 2.74 | 2.53 | 3.73 |
|  | Gemini 3.5 Live Translate | 79.34 | 3.94 | 2.71 | 4.01 |
|  | Hy-SimulMT (Interleave) | 81.34 | 3.64 | 2.36 | 3.46 |

### Multilingual averages across 15 directions excluding Chinese–English

| System | XCOMET ↑ | MetricX ↓ | LAAL ↓ | First text ↓ |
| --- | ---: | ---: | ---: | ---: |
| LunaLT | **87.0** | **2.75** | **1.61** | **3.04** |
| Qwen3.8-LiveTranslate | 86.9 | 3.20 | 2.62 | 4.41 |
| Gemini 3.5 Live Translate | 76.3 | 5.17 | 2.77 | 4.46 |

<details>
<summary>Translation quality by direction (15 directions)</summary>

| Direction | LunaLT<br>XCOMET ↑ | Qwen3.8<br>XCOMET ↑ | Gemini 3.5<br>XCOMET ↑ | LunaLT<br>MetricX ↓ | Qwen3.8<br>MetricX ↓ | Gemini 3.5<br>MetricX ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Chinese → German | 91.8 | **93.8** | 82.0 | 2.20 | **2.03** | 4.36 |
| Chinese → Spanish | 86.7 | **87.6** | 67.1 | **2.58** | 2.72 | 7.01 |
| Chinese → French | 78.7 | **80.4** | 59.7 | **2.79** | 3.04 | 6.36 |
| Chinese → Italian | **87.9** | 85.1 | 66.5 | **2.24** | 2.61 | 6.49 |
| Chinese → Portuguese | **89.1** | 87.8 | 71.0 | **2.29** | 2.65 | 6.72 |
| Chinese → Russian | 86.7 | **87.7** | 73.6 | **2.78** | 3.00 | 6.69 |
| English → German | 94.6 | **94.9** | 92.4 | **2.12** | 2.92 | 2.95 |
| English → Spanish | **91.1** | 89.0 | 85.3 | **2.65** | 3.95 | 4.24 |
| English → French | 83.8 | **84.7** | 80.1 | **3.36** | 4.08 | 4.57 |
| English → Italian | **90.4** | 88.6 | 84.3 | **2.95** | 3.85 | 4.55 |
| English → Portuguese | **91.7** | 89.5 | 85.8 | **3.31** | 4.03 | 4.80 |
| English → Russian | 86.6 | **87.8** | 83.1 | **3.61** | 3.93 | 4.86 |
| Spanish → Chinese | **85.6** | 84.1 | 75.0 | **2.27** | 2.90 | 4.29 |
| French → Chinese | 76.9 | **79.5** | 69.5 | 3.17 | **3.04** | 4.39 |
| Portuguese → Chinese | **83.3** | 82.4 | 68.9 | **2.87** | 3.24 | 5.30 |

</details>

<details>
<summary>Latency by direction (15 directions)</summary>

| Direction | LunaLT<br>LAAL ↓ | Qwen3.8<br>LAAL ↓ | Gemini 3.5<br>LAAL ↓ | LunaLT<br>First text ↓ | Qwen3.8<br>First text ↓ | Gemini 3.5<br>First text ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Chinese → German | **1.65** | 2.78 | 2.79 | **3.46** | 5.02 | 4.86 |
| Chinese → Spanish | **1.62** | 2.69 | 3.04 | **3.53** | 4.90 | 4.99 |
| Chinese → French | **1.61** | 2.75 | 2.55 | **3.45** | 5.05 | 4.80 |
| Chinese → Italian | **1.91** | 2.82 | 2.85 | **3.48** | 5.00 | 4.78 |
| Chinese → Portuguese | **1.69** | 2.65 | 2.85 | **3.52** | 4.91 | 5.00 |
| Chinese → Russian | **1.66** | 2.64 | 3.05 | **3.29** | 4.79 | 5.03 |
| English → German | **1.33** | 2.32 | 2.82 | **2.51** | 3.81 | 4.17 |
| English → Spanish | **1.27** | 2.24 | 2.84 | **2.51** | 3.72 | 4.17 |
| English → French | **1.21** | 2.35 | 2.59 | **2.44** | 3.87 | 3.96 |
| English → Italian | **1.52** | 2.28 | 2.80 | **2.53** | 3.79 | 4.13 |
| English → Portuguese | **1.37** | 2.21 | 2.69 | **2.54** | 3.71 | 4.14 |
| English → Russian | **1.32** | 2.37 | 2.77 | **2.36** | 3.71 | 3.99 |
| Spanish → Chinese | **2.13** | 3.27 | 2.71 | **3.52** | 4.88 | 4.45 |
| French → Chinese | **2.01** | 3.01 | 2.84 | **3.29** | 4.60 | 4.37 |
| Portuguese → Chinese | **1.79** | 2.95 | 2.40 | **3.16** | 4.39 | 4.11 |

</details>

## ACL 60/60

### Terminology accuracy in conference talks (English to Chinese)

| System | Glossary | Term accuracy ↑ | XCOMET ↑ | Distractor matches ↓ |
| --- | --- | ---: | ---: | ---: |
| LunaLT | On | **92.8%** | **86.40** | 14 |
| LunaLT | Off | 85.9% | 86.05 | 9 |
| Hy-SimulMT (translation only) | — | 84.1% | 80.41 | 8 |
| Gemini 3.5 Live Translate | — | 85.4% | 75.71 | **7** |
