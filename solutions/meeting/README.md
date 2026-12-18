# 会议同传

[解决方案索引](../README.md) · [English](README.en.md)

## 开箱方案（C 端与开源自托管单路流程）

公开社区版支持用单路麦克风、WAV 或 macOS `ScreenCaptureKit`（直采 Zoom / Teams / Meet / 腾讯会议系统音频）获取实时字幕和译音，并支持同一设备上的中英轮流对话；多人语音 RTC 会议由官方商业产品提供（具体入口取决于环境与账号权限），社区版多人会议入口关闭。[历史立项归档](../../docs/archive/open-source-plan.md) · [官方产品入口](../../README.zh-CN.md#官方网页版与产品介绍)

1. 启动 Web 社区版，打开「快速开始」（可用[讲座样例 WAV](../classroom/sample-zh.wav)作主讲人音轨），或使用 macOS 社区版直接捕获会议窗口音频。
2. 先用默认模拟模式验证字幕、保存与回放流程，再在后端配置社区版模型服务进行真实翻译。
3. 记录输入与目标语言、字幕与译音延迟，以及停止后是否收齐末段结果。

[部署指南](../../docs/deployment.md) · [可运行的单路 v3 示例](../classroom/README.md) · [社区版验收范围](../../docs/validation.md)

## B 端企业集成架构（多人会议与 RTC 服务端对接 v3 API）

会议 SaaS 或自建 RTC 平台可通过业务服务端对接同传 v3 WebSocket API，按参会人与听众需求分发多语种字幕和译音：

1. **音轨采集与隔离**：在会议服务端接收每位发言人的独立源音轨，**严格隔离合成译音轨与源输入音轨**，防止译音回传触发循环翻译。
2. **服务端鉴权推流**：由服务端持有 `X-API-Key` 连接 v3 接口（切勿将密钥下发浏览器或参会端），为不同发言流建立独立同传会话。
3. **按听众语种分发**：依据每位听众所选目标语言广播对应译文字幕与合成语音流；上线前重点验收**入会/离会、动态切换语种、长会话滚动续接与并发容量**。

[国内同传 API（`simultrans.lunalabs.cn/api`）](https://simultrans.lunalabs.cn/api) · [国际同传 API（`doc.vuilabs.ai`）](https://doc.vuilabs.ai/api-reference/realtime-interpretation/?referralCode=gh_interpret) · [Go v3 示例](../../examples/quickstart/README.md)
