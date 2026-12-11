# 实时同声传译模型评测基准与对比框架

**简体中文** · [English](README.md)

Luna Translator 通过统一的 Go 流式同传中继（`/ws/translate`）支持自由切换多家实时语音同传模型：

- **[Luna 公共 API](https://simultrans.lunalabs.cn/api-docs)**（专用同传，支持 **14 种输入语言 / 19 种输出语言**、粤语 `yue` 译音、结构化术语热词与可选 VAD）
- **OpenAI Realtime API**（`gpt-realtime`，BYOK）
- **Google Gemini Live API**（`gemini-4-live-translate`，BYOK）
- **阿里云百炼 Qwen LiveTranslate**（`qwen3.5-livetranslate-flash-realtime`）
- **自定义 / 全本地开源管线**（如 Whisper / SenseVoice + 本地 LLM + Kokoro / Piper TTS，见 [#46](https://github.com/VUILabsAI/Luna-Translator/issues/46)）

本目录定义了**开放、可复现的同传模型评测框架**，覆盖学术与行业通用的公开基准数据集（**Google FLEURS**、**RealSI**、**CoVoST 2 / MuST-C**）及社区真实场景测试集，帮助开发者和用户在完全一致的 `16 kHz` 音频输入下横向对比各家模型的延迟、准确度、语音自然度与成本差异。

- **提交评测报告（结构化表单）：** [提交同传模型评测报告](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml)
- **评测与数据集征集总帖：** [Issue #90](https://github.com/VUILabsAI/Luna-Translator/issues/90)
- **主观听感对比、问答与投票：** [GitHub Discussions 社区讨论](https://github.com/VUILabsAI/Luna-Translator/discussions)

---

## 一、四大评测赛道（通用公开基准 + 真实场景）

为了同时衡量**多语种覆盖广度**与**真实长时同声传译抗压能力**，评测分为 4 个互补赛道：

| 赛道 | 推荐基准数据集 | 音频形态与时长 | 语种覆盖 | 核心考察点 |
|---|---|---|---|---|
| **赛道 1：多语种广度基准** | **[Google FLEURS](https://huggingface.co/datasets/google/fleurs)**（[论文 arXiv:2205.12446](https://arxiv.org/abs/2205.12446)，CC-BY-4.0） | 清晰朗读平行语料（`16 kHz`，单句约 5–15 秒） | 102 种语言（完整覆盖 Luna 14 输入 / 19 输出语种矩阵，含中、英、日、韩、德、法、西、粤语等） | 多语种准确率、口音鲁棒性、基础 `TTFT`/`TTFA`、快速可复现回归对比 |
| **赛道 2：真实长音频同声传译** | **[RealSI](https://github.com/byteresearchcla/RealSI)**（[论文 arXiv:2407.14718](https://arxiv.org/abs/2407.14718)） | **3–7 分钟连续真实即兴演讲**，覆盖科技、医疗、教育、金融、法律、环保、科学、艺术等 10 大领域 | 中译英（`zh2en`）与英译中（`en2zh`） | **同传场景黄金基准**：延迟与忠实度权衡（`StreamLAAL`）、长流稳定性、漏译/幻觉率、长停顿切分表现 |
| **赛道 3：讲座与多说话人基准** | **[CoVoST 2](https://github.com/facebookresearch/covost)** / **MuST-C** / **CVSS** | 众包多说话人（CoVoST 2）、TED 演讲（MuST-C）、语音到语音配对（CVSS） | `21 → en`、`en → 15`、TED 讲座 | 听课/峰会连续上下文连贯性、多说话人口音泛化、语音到语音译音保真度 |
| **赛道 4：社区真实压力场景** | `benchmarks/datasets/<name>/`（含仓库内置 [`solutions/classroom/sample-zh.wav`](../solutions/classroom/sample-zh.wav)） | 15–120 秒真实或合成场景音频（需开放授权） | 任意语种，优先征集**中英混说**、**粤语（`yue`）**、**专业术语热词**、**嘈杂会议室** | 术语热词命中率（`LUNA_HOTWORDS`）、噪音抗干扰、快语速演讲、停止收音时尾句完整保留 |

> **版权与合规说明：** 请**不要**将第三方大型数据集原始音频（如 FLEURS / RealSI 完整音频包）直接提交到本仓库。提交评测结果 PR 时，只需在 `benchmarks/results/` 下提交评测配置、样本 ID 列表和 Markdown/JSON 报告，音频按官方上游脚本自行获取。仅允许在 `benchmarks/datasets/` 下提交明确开放授权（`CC0` / `CC-BY-4.0`）或合成的小体积自定义样例音频。

---

## 二、统一评测维度

鼓励在每份报告中尽量记录客观测量值，并将**量化指标**与**主观听感体验**分开呈现：

| 分类 | 核心指标 | 口径说明 |
|---|---|---|
| **响应延迟** | **TTFT（首字译文延迟，ms，P50 / P90）** | 从有效语音起始帧到收到首条有效译文字幕的耗时 |
| **出声延迟** | **TTFA（首音译音延迟，ms，P50 / P90）** | 从有效语音起始帧到收到首段非静音译音音频帧的耗时 |
| **长流同传延迟** | **StreamLAAL / AL（秒）** | 3–7 分钟连续音频（如 **RealSI**）上的流式同传平均滞后 |
| **翻译准确度** | **BLEU / chrF++ / COMET / LLM-Judge** | 对照参考译文的语义准确度（请注明评测工具版本或打分 Prompt） |
| **同传忠实度** | **漏译率 & 幻觉率** | 统计整句丢失、无中生有、抢话截断等真实听感痛点 |
| **术语表现** | **热词命中率（%）** | 专有名词、缩略语、行业术语命中率（如对比开启/关闭 `LUNA_HOTWORDS`） |
| **语音与稳定性** | **译音自然度 / 字幕闪烁 / 尾句完整性** | 语音流利度与口音（含粤语）、字幕反复回改闪烁情况、点击停止时尾句是否完整 |
| **单位成本** | **每分钟预估成本（USD / min）** | 换算为每分钟输入音频的 API 费用，方便开发者做成本选型 |

---

## 三、公平复现约定（字节级一致输入）

为确保不同模型对比结果公平可复现，建议遵守：

1. **同一份标准音频**：使用无压缩 **`16 kHz`、16-bit 有符号小端单声道 PCM WAV**（与 [`docs/engineering-streaming.md`](../docs/engineering-streaming.md) 定义的统一协议一致）。
2. **按 `1.0x` 实时速率推流**：通过 Luna Web 社区版工作区选择 WAV 实时推流（或使用后续阶段 B 的一键自动评测脚本），还原真实同传流式节奏。
3. **写明配置与网络环境**：注明 Provider、具体模型 ID、VAD 开关、热词配置、测试地域/网络环境与测试日期。
4. **严禁泄露密钥**：提交日志、报告或 PR 前务必移除 `LUNA_API_KEY`、`OPENAI_API_KEY`、`GEMINI_API_KEY`、`DASHSCOPE_API_KEY`。

---

## 四、社区对比榜单（基线与开放提交）

> **当前状态：** 评测框架已上线，欢迎社区提交首批横向对比数据！可通过 [模型评测表单](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml) 或向 `benchmarks/results/` 提 PR 入榜。

### 赛道 1：Google FLEURS（多语种平行语音）

| 服务商 | 模型 / 配置 | 数据子集与语向 | TTFT（P50/P90） | TTFA（P50/P90） | 译文质量（BLEU / COMET / Judge） | 报告 |
|---|---|---|---|---|---|---|
| **Luna 公共 API** | `LUNA_API_KEY` | `fleurs-test`（`zh → en`、`en → zh`、`zh → yue`、`en → ja/de`） | *待首版基线* | *待首版基线* | *待首版基线* | [提交评测 →](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml) |
| **OpenAI Realtime API** | `gpt-realtime` | `fleurs-test`（`zh → en`、`en → zh`） | *待首版基线* | *待首版基线* | *待首版基线* | [提交评测 →](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml) |
| **Google Gemini Live API** | `gemini-4-live-translate` | `fleurs-test`（`zh → en`、`en → zh`） | *待首版基线* | *待首版基线* | *待首版基线* | [提交评测 →](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml) |
| **百炼 Qwen LiveTranslate** | `qwen3.5-livetranslate-flash-realtime` | `fleurs-test`（`zh → en`、`en → zh`） | *待首版基线* | *待首版基线* | *待首版基线* | [提交评测 →](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml) |

### 赛道 2：RealSI（3–7 分钟连续真实同声传译）

| 服务商 | 模型 / 配置 | 分集与语向 | StreamLAAL / TTFT | TTFA | 忠实度与漏译观察 | 每分钟成本 | 报告 |
|---|---|---|---|---|---|---|---|
| **Luna 公共 API** | `LUNA_API_KEY` | `RealSI`（`zh2en` / `en2zh`） | *待首版基线* | *待首版基线* | *待首版基线* | *待补充* | [提交评测 →](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml) |
| **OpenAI Realtime API** | `gpt-realtime` | `RealSI`（`zh2en` / `en2zh`） | *待首版基线* | *待首版基线* | *待首版基线* | *待补充* | [提交评测 →](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml) |
| **Google Gemini Live API** | `gemini-4-live-translate` | `RealSI`（`zh2en` / `en2zh`） | *待首版基线* | *待首版基线* | *待首版基线* | *待补充* | [提交评测 →](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml) |
| **百炼 Qwen LiveTranslate** | `qwen3.5-livetranslate-flash-realtime` | `RealSI`（`zh2en` / `en2zh`） | *待首版基线* | *待首版基线* | *待首版基线* | *待补充* | [提交评测 →](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml) |

### 赛道 4：仓库内置听课样例与真实场景参考

| 服务商 | 模型 / 配置 | 样例与语向 | 原音 → 译音时长 | 关键核验结果 | 记录 |
|---|---|---|---|---|---|
| **Luna 公共 API（v3）** | 国内同传 v3（`X-API-Key`） | [`solutions/classroom/sample-zh.wav`](../solutions/classroom/sample-zh.wav)（`zh → en`） | `13.81 s → 15.03 s` | 真实端到端中译英译文与英文合成语音已归档，无截断 | [实测验收记录](../solutions/classroom/validation.md) |

---

## 五、目录结构与 `manifest.jsonl` 规范

为方便后续阶段 B 的**一键自动评测脚本**直接读取，自定义数据集与报告请按如下结构组织：

```text
benchmarks/
├── README.md                      # 英文评测规范与总榜
├── README.zh-CN.md                # 本文件（简体中文规范与总榜）
├── templates/
│   └── result-template.md         # 评测报告 Markdown 模板
├── datasets/
│   └── <dataset-name>/            # 开放授权小体积自定义测试集（CC0 / CC-BY-4.0）
│       ├── README.md              # 场景、录制条件与授权说明
│       ├── manifest.jsonl         # 音频清单（结构见下）
│       └── audio/                 # 16 kHz 16-bit 单声道 PCM WAV
└── results/
    └── YYYY-MM-DD-<track>-<tag>.md  # 社区提交的评测报告
```

### `manifest.jsonl` 示例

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

## 六、如何参与评测

1. **快速提交（无需 Git）：** 直接填写 [同传模型评测报告表单](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml)，或在 [GitHub Discussions](https://github.com/VUILabsAI/Luna-Translator/discussions) 发帖分享真实听感。
2. **PR 入榜：** 复制 [`benchmarks/templates/result-template.md`](templates/result-template.md) 为 `benchmarks/results/YYYY-MM-DD-<track>-<name>.md`，填写结果后提交 PR 并关联 `#90`。
3. **下一步（阶段 B 规划）：** 提供一键自动评测 CLI 脚本，自动将同一段 WAV 或 `manifest.jsonl` 通过 `/ws/translate` 依次跑完 `.env` 里已配置的所有模型，自动统计 `TTFT` / `TTFA` 并直接生成可粘贴的 Markdown 对比表。
