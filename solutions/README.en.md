# Luna Interpretation Solutions (Consumer Out-of-the-Box vs. B2B Integration)

[Project home](../README.md) · [中文](README.md)

This directory covers four core scenarios — classrooms, meetings, livestreams, and calls — with a clear split between **out-of-the-box usage (Consumer / Self-Hosted)** and **enterprise system integration (B2B backend calling the v3 API)**.

## Scenario Matrix

| Scenario | Out-of-the-Box (Official App / Self-Hosted) | Enterprise Integration (B2B v3 API Architecture) | Guide |
|---|---|---|---|
| **Classrooms & Lectures** | Single-presenter mic/WAV live captions & speech; planned 1-to-N QR broadcast rooms ([#57](https://github.com/VUILabsAI/Luna-Translator/issues/57)) | Server ingests the presenter audio track and fans out multilingual text/audio to student apps or venue screens (includes verified `13.81 s` audio & logs) | [classroom/](classroom/README.en.md) |
| **Meetings** | Web solo mic/WAV interpreting, or macOS ScreenCaptureKit desktop meeting capture | Server isolates each speaker track to prevent echo feedback and routes translations by listener language | [meeting/](meeting/README.en.md) |
| **Livestreaming (OBS)** | Crash-free out-of-process OBS Browser Source bilingual overlay (`/overlay` + `/ws/overlay`) | Separate virtual audio / multi-track routing for original presenter audio + translated speech track | [livestream/](livestream/README.en.md) |
| **Voice Calls** | Single-device ZH↔EN free conversation (auto-detect speaker / manual lock) and dual-track replay | Dual-direction track injection into third-party WebRTC / SIP gateways, or direct [Bilingual API](https://simultrans.lunalabs.cn/api-docs?doc=bilingual) ([`examples/bilingual/`](../examples/bilingual/README.en.md)) | [calls/](calls/README.en.md) |

## Two Integration Paths & Protocol Boundaries

1. **B2B System Integration (Direct Simultaneous Interpreting v3 API, `X-API-Key`)**:
   - No community frontend deployment needed. Your backend connects directly over WebSocket:
     - **Global / Overseas**: `wss://api.vuilabs.ai/v1/interpret/stream` · [Global API Reference (`doc.vuilabs.ai`)](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret) ([Get API Key](https://www.vuilabs.ai?referralCode=gh_interpret))
     - **Mainland China**: `wss://api.vuilabs.cn/v1/interpret/stream` · [Mainland China API Docs (`doc.vuilabs.cn`)](https://doc.vuilabs.cn/api-reference/live-translate/)
   - Runnable CLI reference: [Go Quickstart](../examples/quickstart/README.en.md). Keep `X-API-Key` strictly on your own backend.
2. **Self-Hosted Open-Source Workspace (Docker Compose + Go Relay, `Authorization: Bearer` / BYOK)**:
   - Run `./start.sh` to start the open-source Web UI + Go backend (`/ws/translate`), supporting **Luna**, **OpenAI Realtime**, **Google Gemini Live**, and **Alibaba Model Studio** (plus zero-key simulation mode).
   - The community backend's Luna adapter uses `LUNA_WS_URL` + `Authorization: Bearer`; **do not mix its credentials or endpoints with the direct `X-API-Key` v3 API**. [Deployment guide](../docs/deployment.md) · [Community protocols](../docs/providers.en.md)
