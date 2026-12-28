# 听课与讲座同传

[解决方案索引](../README.md) · [English](README.en.md)

## 开箱方案（C 端与开源自托管）

- **单人听课 / 会场旁听**：可直接使用 Luna 官方客户端，或在自托管社区版（Web / macOS `ScreenCaptureKit` / iOS / Android）中打开单人同传，实时接收原文字幕、目标语译文与低延迟译音。
- **社区演进方向**：1 对 N 扫码免安装多语广播房间正在规划中（见 [Issue #57](https://github.com/VUILabsAI/Luna-Translator/issues/57)）。

## B 端系统集成方案（Go Quickstart 直连同传 v3 API）

在线教育平台、高校公开课或大型峰会可将讲师音频流直连同传 v3，由业务服务端统一分发给多语种听众端与会场大屏。以下为仓库内置的可运行单路讲师音轨示例：

### 运行示例

安装 Go 1.26.10 或更新版本。在本机环境中配置 `VUILABS_API_KEY`，使用已开通国内同传 v3 权限且有可用额度的 Key（海外部署请设置 `VUILABS_WS_BASE_URL=wss://api.vuilabs.ai`，详情见 [国际同传 v3 文档](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret)）。示例会把音频发送给 v3 服务。随附的 [中文讲座 WAV](sample-zh.wav) 由 eSpeak NG 合成，格式为 16 kHz 单声道 PCM16。[Go Quickstart](../../examples/quickstart/README.md)

在仓库根目录运行，先确认可以收到译文。

```sh
go -C examples/quickstart run . -input ../../solutions/classroom/sample-zh.wav -source zh -target en -text-only
```

要生成译音，在同一位置运行以下命令。`michael` 是示例预置音色，可按 [国内同传 API 音色目录（`doc.vuilabs.cn`）](https://doc.vuilabs.cn/api-reference/live-translate/#音色目录查询)（[国际 `doc.vuilabs.ai`](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret#list-voices)）替换。请为每次运行选择一个尚不存在的输出文件。

```sh
mkdir -p output
go -C examples/quickstart run . -input ../../solutions/classroom/sample-zh.wav -source zh -target en -voice michael -output ../../output/classroom-zh-en.wav
```

成功后，终端会显示译文，标准错误会给出 `request_id`（可用于[用量与中断查询（国内 `doc.vuilabs.cn`）](https://doc.vuilabs.cn/api-reference/live-translate/#用量额度与中断) / [国际 `doc.vuilabs.ai`](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret#metering-quota-grace-period-and-usage-query)），第二条命令还会生成 `output/classroom-zh-en.wav`。样例讲的是声音如何在空气中传播，译文措辞随模型输出变化。

### 真实 v3 验收结果

同一段讲座音频通过了仅译文和预置音色两种模式。两次输出的英文一致，带译音模式生成了 7.76 秒的 WAV。[英文译文](translation-en.txt) · [英文译音](translation-en.wav) · [验收记录](validation.md)

### 无 Key 验证与架构要点

```sh
go -C examples/quickstart test -race ./...
```

测试用本地模拟 WebSocket 核验协议与失败处理，不调用真实模型。完整课程接入时，由业务服务端持有 `X-API-Key`、接收讲师音轨并按听众语种分发结果；长课应按服务的会话时长与并发限制设计切换及收尾。[国内同传 API（`doc.vuilabs.cn`）](https://doc.vuilabs.cn/api-reference/live-translate/) · [国际同传 API（`doc.vuilabs.ai`）](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret)
