# 模型服务与通信协议

**简体中文** · [English](providers.en.md)

本项目只公开应用及调用端。使用模型需要您自己的服务账号、API 权限及额度。

## Luna 公共 API（首选，专用同传）

文档与密钥申请：社区版 Bearer 见 [Luna 公共 API（`simultrans.lunalabs.cn/api-docs`）](https://simultrans.lunalabs.cn/api-docs)；直连同传 v3 API 见 [国内文档（`doc.vuilabs.cn`）](https://doc.vuilabs.cn/api-reference/live-translate/) · [国际文档（`doc.vuilabs.ai`）](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret)（支持 **14 种输入语言、19 种输出语言**，含粤语音轨、结构化术语热词与可选 VAD；也欢迎参与 [Issue #90 多 API 同传评测与数据集共建](https://github.com/VUILabsAI/Luna-Translator/issues/90)）。

后端用 `Authorization: Bearer <your-key>` 连接 `LUNA_WS_URL`。服务端代码位于 `backend/providers/lunapublic/`，凭据不下发浏览器。如需跳过自托管中继、在自有业务中通过 `X-API-Key` 直连同传 v3 接口（`/v1/interpret/stream`），中国大陆请参考 **[国内同传 API 文档（`doc.vuilabs.cn`）](https://doc.vuilabs.cn/api-reference/live-translate/)**，海外请参考 **[国际同传 API 文档（`doc.vuilabs.ai`）](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret)** 及 [`examples/quickstart/`](../examples/quickstart/README.md)。

连接后发送 `action=start`，设置 `source_lang`、`target_lang` 和 `enable_tts=true`。社区版默认使用 `tts_backend=lunasi-tts-sc`、`voice_mode=preset`、`voice=avery`。收到 `started` 后，以实时节奏发送 16 kHz 单声道 PCM16 小端二进制块，每包最多 1 秒。一次连接只发送一次 `start`。两段录音之间可以继续送音，所有输入发完再发送一次 `action=finish`，继续接收到 `completed`。

### 热词与 VAD

可在本地 `.env` 设置以下选项，再重新运行启动脚本：

```dotenv
LUNA_ENABLE_VAD=false
LUNA_HOTWORDS='[{"source":"西湖","target":"West Lake"}]'
```

- `LUNA_HOTWORDS` 是结构化词对，每项只含 `source` 和 `target`。最多 20 对，每个词去除首尾空白后为 1–50 字符，同一个源词只出现一次。省略或设置 `[]` 使用标准翻译。词对作为部署配置，会附加到每条 Luna 上游调用。多目标语言部署宜使用各语种通用的固定译法。生成的完整提示词还受上游字符数和 token 限制。
- Bearer 接口拒绝 `system_prompt`，包括空字符串和 `null`。社区版发送结构化词对，旧的自由提示词无法设置翻译行为。
- `LUNA_ENABLE_VAD` 默认关闭，设为 `true` 开启推理侧 VAD。停顿后的输出时机由上游决定。连续 60 秒没有有效音频时，上游会自动收尾，WebSocket 心跳不算音频。发送的静音 PCM 仍按输入音频计量。详情见[官方 VAD 参数和用量说明](https://simultrans.lunalabs.cn/api-docs#parameters)。

- `MAX_SEGMENT_SECONDS`（对所有提供方生效，默认 `45`）限制连续无静音音频（系统音频、背景音乐、会议室噪声）下单个原文字幕段保持未结束的最长输入音频秒数。`0` 关闭限制，`1`–`9` 会被提升为 `10`。实现细节见 `docs/engineering-streaming.md`。
- `CAPTION_STABILIZER_ENABLED`（对所有提供方生效，默认 `false`）隐藏重复的实时字幕，以及短暂变短的预览字幕。

`translation` 是增量文本，每条 `speech` / `speech_chunk` JSON 后是对应的 float32 小端二进制音频。适配器校验音频包长度、采样率和非有限样本，并转换为社区 Web 的 PCM16 事件。语音段编号独立于文本编号。`translation_complete` 后仍可能收到译音。如果 `completed` 标记 `partial`，社区版报告不完整输出。上游发送 `usage` 后结束，可通过[上游用量收据](https://simultrans.lunalabs.cn/api-docs#receipts)按 `session_id` 查询分项 token。

### 中英自由对话（Bilingual Free Conversation）API

除了单向同传 `/v1/realtime/translate` 外，Luna 公共 API 还提供了**单连接中英双向自动识别**接口（复用同一 `LUNA_API_KEY` 与 `Authorization: Bearer` 鉴权，无需额外部署百炼 ASR 即可获得双向原文、译文与音色克隆译音）：

- 文档：[中英互译 API 使用说明（`simultrans.lunalabs.cn/api-docs?doc=bilingual`）](https://simultrans.lunalabs.cn/api-docs?doc=bilingual)
- 独立 Python 示例与无 Key 单元测试：[`examples/bilingual/`](../examples/bilingual/README.md)
- 默认端点与环境变量：`LUNA_BILINGUAL_WS_URL=wss://simultrans.lunalabs.cn/v1/realtime/translate/bilingual`，`LUNA_BILINGUAL_MOD=fast`（可选 `fast` 低延迟 / `slow` 稳健模式）
- 热词兼容：社区版同时接受 `LUNA_HOTWORDS` 中的 `[{"source":"...","target":"..."}]` 与双语格式 `[{"zh":"...","en":"..."}]`（最多 20 对，自动去重映射为双语词表）
- 计量规则：按单向同传的 **2 倍**扣除账户 Token（输入音频每秒 7 Token × 2、双方向译文 Token 相加 × 2、双方向译音每秒 12.5 Token × 2，识别原文不计费，`fast` 与 `slow` 费率相同）

Web 端「对话」模式在 `DEMO_MODE=true` 或配置 `LUNA_API_KEY` 时自动启用「自动识别」开关（`GET /api/config` 下发 `conversationAuto` 能力声明）；支持说话语言自动归属、会中点按手动锁定与恢复自动、译音播报中点按打断，以及双方向独立音轨持久化回放。其他服务商（OpenAI / Gemini / 百炼）及分侧双麦克风场景保持手动轮流切换。

### 双段协议检查

`go -C backend test ./providers/lunapublic -run TestBearerTwoSegments -v -count=1` 使用本地模拟服务。在 VAD 开和关两组中分别通过同一条连接发送两段输入，校验两段译文、合成语音帧、独立语音段编号及模拟用量。真实复测时建议使用两句易区分且有权提交的录音，中间插入约 2 秒静音，两段发完才 `finish`。记录第二段的文本和对应 PCM、`usage`、`completed`，按同一 `session_id` 核对上游收据。

## OpenAI Realtime API（全球通用 BYOK）

只要有 OpenAI API Key，无需本地 GPU 即可在 1 分钟内跑通真实双语实时同传：

```dotenv
DEMO_MODE=false
OPENAI_API_KEY=sk-...
# 可选覆盖（以下为默认值）
OPENAI_REALTIME_MODEL=gpt-realtime
OPENAI_REALTIME_VOICE=alloy
OPENAI_TRANSCRIBE_MODEL=gpt-4o-mini-transcribe
OPENAI_REALTIME_URL=wss://api.openai.com/v1/realtime
```

- 适配器位于 `backend/providers/openai/`。客户端向 `/ws/translate` 发送 16 kHz 单声道 PCM16 音频，适配器在服务端连续重采样为 OpenAI Realtime 要求的 **24 kHz PCM16** 后推流，并将服务端返回的 24 kHz PCM16 译音及字幕归一化为统一事件流。
- 未配置 `LUNA_API_KEY` 时，设置 `DEMO_MODE=false` 与 `OPENAI_API_KEY` 后，工作区默认自动选中 `openai`；同时配置多个服务商时可在设置中自由切换。
- 支持 18 种输入语言（含 `zh`、`en`、`ja`、`ko`、`de`、`fr`、`es`、`it` 等）及 18 种目标语言的文本与语音输出，亦可通过 `OPENAI_REALTIME_URL` 接入兼容 OpenAI Realtime 协议的自定义网关。

## Google Gemini Live API（全球通用 BYOK）

只要有 Gemini API Key，即可使用 `gemini-4-live-translate` 模型进行实时语音到语音同传：

```dotenv
DEMO_MODE=false
GEMINI_API_KEY=...
# 可选覆盖（以下为默认值）
GEMINI_LIVE_MODEL=gemini-4-live-translate
GEMINI_LIVE_VOICE=
GEMINI_LIVE_URL=wss://generativelanguage.googleapis.com/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent
```

- 适配器位于 `backend/providers/gemini/`。客户端向 `/ws/translate` 发送的 16 kHz 单声道 PCM16 音频无需重采样，直接以 `audio/pcm;rate=16000` 推流；服务端返回 24 kHz PCM16 译音，输入/输出转写归一化为统一的字幕事件流。收到 `setupComplete` 后才开始发送音频，字幕仅在 `turnComplete` 或 `interrupted` 时提交分段（`generationComplete` 不结束分段；被打断的分段在 `turnComplete` 或下一次生成前保持同一 ID；排空结束时会提交剩余草稿）。格式错误的 JSON 帧按脱敏的协议错误上报，未知字段会被忽略。结束时发送 `audioStreamEnd` 并排空：默认等待 3 秒空闲窗口；若最后一轮结束后仍发送过音频，则使用 8 秒首次响应宽限，总计不超过 30 秒上限。上限时仍未完成的生成，或在 `turnComplete` 之前被正常关闭截断，均按错误上报而非正常结束。`echoTargetLanguage` 为 `false`，因此当输入已是目标语言时，Gemini 可能保持静默（不产生译音或译文），而不会重复原话。
- Gemini 每个会话只支持一种目标语言，因此多目标语言时后端会为每个目标各建立一个上游会话。`zh` 自动映射为 `zh-Hans`，`pt` 映射为 `pt-BR`；源语言由模型自动识别。
- 默认由 Gemini 复刻说话人音色；设置 `GEMINI_LIVE_VOICE`（如 `Kore`）可固定使用预设音色。翻译模型支持建立会话时的翻译类系统指令但不支持工具调用，本适配器目前不设置系统指令。`GEMINI_LIVE_URL` 仅允许对回环地址使用 `ws://`。API Key 通过 `key` 查询参数传给 Google，不会写入日志或错误信息。
- 设置 `GEMINI_API_KEY` 后后端自动注册 `gemini`（显示为 `Gemini Live`），并通过 `GET /api/config` 对外声明。

## 百炼

配置 `DASHSCOPE_API_KEY`、`DASHSCOPE_WORKSPACE_ID`、`DASHSCOPE_REGION`。原文识别通过 `qwen3-asr-flash-realtime`；可以使用 `DASHSCOPE_ASR_URL` 覆盖工作空间派生的 WebSocket 地址。Luna 原文与译文由两条独立模型链路生成，可能在措辞和时间边界上不完全一致。

向量评分使用 `text-embedding-v4` 的 OpenAI 兼容 `/embeddings` 接口，由 `DASHSCOPE_EMBEDDING_URL` 指定完整地址。请求包含本次原文与译文两段文本。当前应用只返回**整段近似配对与余弦相似度**；这不是逐句对齐准确率保证，也不包含内部 Embedding 对齐模型。

若需使用百炼 LiveTranslate 翻译，在 `.env` 设置 `DEMO_MODE=false`、`ENABLE_BAILIAN_TRANSLATE=true`，填写上述 API Key、工作空间和地域，再用启动脚本重建容器。Web 单人同传的「翻译服务」设置可在已配置的 Luna 与 **Qwen LiveTranslate** 间切换。只有百炼就绪时，Web 会自动选用百炼。选中百炼后，从原文语言菜单选择中文、英语、德语、西班牙语、意大利语、瑞典语、法语、荷兰语或丹麦语。切换到其他服务后会回到该服务支持的输入语言。模型权限与地区需在百炼工作空间中确认。[百炼官方语言说明](https://help.aliyun.com/en/model-studio/qwen3-5-livetranslate-flash-realtime#supported-languages)

## 本地同传（实验性）

先用一个人、一种目标语言试通字幕。关闭模拟模式后，填入任意一个本地服务地址即只启用本地模型。必须同时配置识别和流式翻译。配置无效时后端拒绝启动，请求失败时提示出错的环节，不会切到云端。请先下载模型并核对模型及音色许可。各服务的联网行为由部署者负责，建议断开外网验收。

**单机运行。** 先启动兼容 OpenAI 转写接口的服务。下面用 CPU 版 [FunASR 和 SenseVoice](https://github.com/modelscope/FunASR/blob/main/docs/agent_integration.md#http-server)，首次运行会下载模型。

```bash
python3 -m venv .venv
. .venv/bin/activate
python -m pip install torch torchaudio
python -m pip install funasr fastapi uvicorn python-multipart
funasr-server --host 127.0.0.1 --port 8000 --model sensevoice --device cpu
```

启动 Ollama 并拉取 `qwen2.5:3b`，也可以换成已安装且支持 SSE 流式对话的翻译模型。另开终端，在仓库根目录启动后端。请留出 8080 端口，在可信机器上运行并限制端口访问。

```bash
export DEMO_MODE=false DATA_DIR="$HOME/.luna-local"
export LOCAL_STT_URL=http://127.0.0.1:8000/v1/audio/transcriptions
export LOCAL_STT_MODEL=sensevoice
export LOCAL_LLM_URL=http://127.0.0.1:11434/v1/chat/completions
export LOCAL_LLM_MODEL=qwen2.5:3b
go -C backend run .
```

在第三个终端依次运行 `npm ci` 和 `npm run dev --workspace web -- --host 127.0.0.1`。打开 `http://127.0.0.1:5173`，使用 `$HOME/.luna-local/admin-password` 中自动生成的密码登录。选择中译英并点击「快速开始」，说一句短句后停顿。应先看到原文，再看到逐步更新的译文。停止时会处理最后一句。输入可选 `zh`、`en`、`ja`、`ko`、`yue`，实际语种能力取决于模型。暂不支持声音克隆和多个目标语言。

- **译音。** 如需播报，在启动前将 `LOCAL_TTS_URL` 设为完整的 `/v1/audio/speech` 地址，同时设置 `LOCAL_TTS_MODEL` 和 `LOCAL_TTS_VOICE`。服务需按 `response_format=pcm` 返回 24 kHz 单声道有符号 16 位小端裸 PCM。英语音色设置 `LOCAL_TTS_LANGUAGE=en` 后，其他语言只显示字幕。仅多语音色可留空该项。
- **时延。** 后端遇到停顿（`LOCAL_SILENCE_MS` 默认 500，范围 400–700）或达到时长上限（`LOCAL_MAX_SECONDS` 默认 12，范围 2–30）时提交一段 WAV，译文定稿后依次合成。每个阶段（`STT`、`LLM`、`TTS`）均可配置 `LOCAL_<stage>_API_KEY` 和 `LOCAL_<stage>_TIMEOUT_MS`，超时默认 30000 毫秒，范围 1–300000。
- **网络。** 完整 HTTP(S) 地址只接受 localhost、回环地址或私网 IP，禁用跳转和环境代理。[独立部署示例](local-offline-stacks.md) 单独启动模型服务。容器中的回环地址指向容器自己。用 Docker 时，在仓库根目录 `.env` 填入后端容器可访问的私网 IP 地址和模型名，运行以下命令并打开 `http://127.0.0.1:8088`。

```bash
docker compose -f compose.yaml -f solutions/local/compose.relay.yaml up -d --build
```

## 浏览器到社区后端

1. `POST /api/community/login` 换取工作区 access token。
2. 带 Bearer 调用 `POST /api/consumer/ws/session`，指定 `provider`，获得 `sessionId` 与一次性 `ticket`。
3. 连接同源 `/ws/translate`，首个 JSON 为 `type=start`，包含上述票据、provider、sourceLanguage、targetLanguages。
4. 发送 16 kHz 单声道 PCM16 二进制。结束发送 `type=stop`，继续接收字幕、音频和 `state=finished`。

票据与 provider/sessionId 绑定，30 秒有效。已就绪服务在 `GET /api/config` 的 `providers[].sourceLanguages` 报告支持的输入语言。百炼为 `zh`、`en`、`de`、`es`、`it`、`sv`、`fr`、`nl`、`da`，Luna 和模拟服务为 `zh`、`en`。顶层 `consumerSourceLanguages` 提供旧版客户端通用的中英文列表。单次最多 3 个不重复目标语言，每个部署最多同时接收 4 条连接，每条最多 30 分钟，每方向音频内存上限 64 MiB。上游提供方的并发和额度可能更低。百炼模型的语言能力以[官方 Qwen3.5 LiveTranslate 文档](https://help.aliyun.com/en/model-studio/qwen3-5-livetranslate-flash-realtime)为准。

同一服务商的 `targetLanguages` 报告可选的目标语言，`audioTargetLanguages` 报告其中带译音的语种。Web 单人同传在 Luna 服务就绪时开放粤语（`yue`）字幕和译音，已保存会话的粤语音轨可通过 `output-yue` 回放。百炼的斯瓦希里语（`sw`）使用仅字幕模式。顶层 `consumerTargetLanguages` 继续给旧客户端提供通用的语种列表。

模型未配置、鉴权失败、连接中断或超时时，应用返回错误；不会用模拟结果替代真实会话。`DEMO_MODE=true` 时只注册模拟服务，固定示例与提示音始终明确标注。

社区 v0.1 的单人字幕按整段、双向字幕按每轮发言展示，避免把独立 ASR 和译音的不同分句误配。Embedding 适配接口可独立调用与扩展，不能推断出已验证的逐句边界。

纯本地离线同传的模型方案调研、独立参考部署与硬件分档见 [纯本地离线语音到语音方案调研（英文）](local-offline-stacks.md)。
