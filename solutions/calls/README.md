# 通话同传

[解决方案索引](../README.md) · [English](README.en.md)

## 开箱方案（C 端与开源自托管可用范围）

公开社区版提供单设备上的**中英面对面轮流对话**，用于验证两个翻译方向和同一设备上的双轨回放；站内远程多人语音可参考官方产品能力。[历史立项归档](../../docs/archive/open-source-plan.md) · [会议同传](../meeting/README.md)

## B 端企业集成架构（WebRTC 通话 / 电话 SIP 网关接入 v3 API）

第三方语音/视频通话、跨国客服中心及电话 SIP 系统接入双向实时同传时，由业务服务端充当媒体与同传桥接层：

1. **双路独立取流**：通过自己的通话平台或 SIP 媒体网关分别取得通话双方 A 和 B 的原始音轨，在服务端按方向各自建立 v3 同传连接（服务端持有 `X-API-Key`）。
2. **双向译音回注与回声隔离**：把 A 的译音路由给 B、把 B 的译音路由给 A，字幕随对应方向同步分发；**原声与合成译音使用独立音轨**，严禁让回注译音再次进入识别输入。
3. **挂断收尾与异常降级**：挂断时先结束两路音频输入，等待尾部译文/译音收齐再释放会话并记录 `request_id`。

可先用 [听课示例](../classroom/README.md) 验证单路音频进出，再用两段各自授权的录音验证双向并发。真实通话部署还需验收**重叠讲话（双讲）、回声消除（AEC）、静音检测、挂断收尾与并发上限**。[国内同传 API（`simultrans.lunalabs.cn/api`）](https://simultrans.lunalabs.cn/api) · [国际同传 API（`doc.vuilabs.ai`）](https://doc.vuilabs.ai/api-reference/realtime-interpretation/?referralCode=gh_interpret)
