# Luna 同传解决方案（C 端开箱 vs B 端集成）

[项目首页](../README.zh-CN.md) · [English](README.en.md)

本目录覆盖听课、会议、直播与通话四大高频场景，并明确区分 **「开箱方案（C 端 / 自托管直接用）」** 与 **「企业集成方案（B 端业务系统直连同传 v3 API）」**。

## 四大场景方案对照

| 场景 | 开箱方案（C 端官方版 / 开源自托管） | 企业系统集成（B 端业务接入 v3 API） | 详细文档 |
|---|---|---|---|
| **听课与讲座** | 单讲师开麦或 WAV 获取双语字幕与译音；规划扫码免安装 1 对 N 广播房间（[#57](https://github.com/VUILabsAI/Luna-Translator/issues/57)） | 服务端接入讲师单路音轨，向多语种学生端或会场屏幕分发译文与合成译音（含 `13.81 s` 实测音频与验收记录） | [classroom/](classroom/README.md) |
| **会议同传** | Web 单路麦克风/WAV 字幕译音，或 macOS ScreenCaptureKit 捕获桌面会议音频 | 服务端隔离每位发言人的独立音轨推流，按听众语言分发结果并防止译音回注 | [meeting/](meeting/README.md) |
| **直播同传（OBS）** | 进程外 OBS Browser Source 透明双语字幕源（`/overlay` + `/ws/overlay`，不崩 OBS） | 搭配虚拟声卡 / 多轨混音向直播平台输出独立翻译音轨 | [livestream/](livestream/README.md) |
| **通话同传** | 同一设备上中英自由对话（自动识别说话语言 / 手动锁定）与双轨回放 | 接入第三方 WebRTC 或电话 / SIP 媒体网关，或直连[中英互译 API](https://simultrans.lunalabs.cn/api-docs?doc=bilingual)（[`examples/bilingual/`](../examples/bilingual/README.md)）实现双向音轨与挂断收尾 | [calls/](calls/README.md) |

## 两条接入路径与协议边界

1. **B 端业务系统集成（推荐直连同传 v3 API，`X-API-Key`）**：
   - 无需部署社区版 Web/后端，自有服务端直接建立 WebSocket 连接：
     - **中国大陆**：`wss://api.vuilabs.cn/v1/interpret/stream` · [国内同传 API 文档（`doc.vuilabs.cn`）](https://doc.vuilabs.cn/api-reference/live-translate/)
     - **海外 / 国际**：`wss://api.vuilabs.ai/v1/interpret/stream` · [国际同传 API 文档（`doc.vuilabs.ai`）](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret)（[获取 API Key](https://www.vuilabs.ai?referralCode=gh_interpret)）
   - 可运行命令行参考实现见 [Go Quickstart](../examples/quickstart/README.md)。Web 或客户端产品集成时，请始终由服务端持有 `X-API-Key`。
2. **部署开源应用 / 二次开发（Docker Compose + Go 中继，`Authorization: Bearer` / BYOK）**：
   - 使用 `./start.sh` 一键启动开源 Web 与 Go 社区版后端（`/ws/translate`），支持 **Luna**、**OpenAI Realtime**、**Google Gemini Live** 与 **阿里云百炼**；默认模拟模式可免 Key 体验。
   - 社区版后端的 Luna 适配器使用 `LUNA_WS_URL` + `Authorization: Bearer`，**请勿与直连 v3 API 的 `X-API-Key` 端点及凭据混用**。[部署指南](../docs/deployment.md) · [模型配置与协议](../docs/providers.md)
