# 中英自由对话 API 示例（Bilingual Free Conversation）

简体中文 · [English](README.en.md)

本示例直连 **Luna 公共中英互译（自由对话）WebSocket API**（`wss://simultrans.lunalabs.cn/v1/realtime/translate/bilingual`），用**单条连接**自动识别说话语言（中文 / 英文），无需手动切换方向即可实时输出原文、译文和克隆译音。

- 在线接口文档：[中英互译 API 使用说明（`simultrans.lunalabs.cn/api-docs?doc=bilingual`）](https://simultrans.lunalabs.cn/api-docs?doc=bilingual)
- 鉴权方式：WebSocket 握手请求头 `Authorization: Bearer <BILINGUAL_API_KEY>`（复用控制台创建的 API Key，脚本兼容 `LUNA_API_KEY`）
- 计量说明：按单向同传的 **2 倍**扣除账户 Token（输入音频每秒 7 Token × 2、双方向译文 Token 相加 × 2、双方向译音每秒 12.5 Token × 2，识别原文不计费，`fast` 与 `slow` 费率相同）

## 安装与运行

需要 Python 3.11+ 和 16 kHz 单声道 PCM16 WAV 输入文件。

```sh
python3 -m pip install -r examples/bilingual/requirements.txt
export BILINGUAL_API_KEY="<YOUR_API_KEY>"

# 仅输出实时原文与译文（默认 fast 低延迟模式）
python3 examples/bilingual/bilingual.py input.wav

# 稳健模式（slow）并按方向保存 24 kHz 单声道 f32le 译音
python3 examples/bilingual/bilingual.py input.wav --mod slow --audio-dir audio

# 传入双向热词（最多 20 对）
python3 examples/bilingual/bilingual.py input.wav \
  --hotwords '[{"zh":"临窗席位","en":"window seats"},{"zh":"登机口","en":"boarding gate"}]'
```

可选环境变量：
- `BILINGUAL_WS_URL`：覆盖默认地址 `wss://simultrans.lunalabs.cn/v1/realtime/translate/bilingual`
- `BILINGUAL_HOTWORDS`：默认热词 JSON 数组

## 核心参数与事件

- `start` 参数：`mod`（`fast` / `slow`）、`enable_asr`、`enable_tts`、`hotwords`（`[{"zh":"...","en":"..."}]`）
- 下行事件：`session_opened`、`started`、`vad_started`、`asr_partial` / `asr_final`、`direction`（`zh_to_en` / `en_to_zh`）、`translation`、`speech_chunk`（后紧跟二进制 `pcm_f32le`）、`speech_done`、`segment_complete`、`vad_complete`、`usage`、`completed`

## 无 Key 单元测试

```sh
python3 -m unittest discover -s examples/bilingual -p 'test_*.py'
```
