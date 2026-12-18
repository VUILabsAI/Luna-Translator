# Call interpretation

[Solutions index](../README.en.md) · [中文](README.md)

## Out-of-the-Box (Consumer & Self-Hosted Scope)

The public community edition provides **Chinese–English face-to-face turn-taking** on one device to verify two translation directions and dual-track playback. Official hosted products serve as a reference for remote multi-party voice. [Historical open-source scope](../../docs/archive/open-source-plan.md) · [Meeting interpretation](../meeting/README.en.md)

## Enterprise Integration Architecture (WebRTC / Telephony SIP Gateway + v3 API)

When embedding bidirectional live interpretation into third-party voice/video calls, contact centers, or telephony SIP media gateways:

1. **Separate upstream tracks**: Capture independent raw audio tracks for participant A and participant B in your call platform or SIP media gateway, and open one server-side v3 WebSocket stream per direction (keeping `X-API-Key` on your server).
2. **Echo-isolated audio injection**: Route A's translated speech to B and B's to A while delivering captions per direction. Keep original and synthesized tracks separated so translated speech never re-enters the input stream.
3. **Clean hangup finalization**: On call hangup, close both audio inputs cleanly, drain trailing translations/speech, release resources, and store `request_id` for metering audit.

Start with the [classroom example](../classroom/README.en.md) to verify single-direction streaming, then test both directions with authorized audio clips. Production call rollouts must separately verify overlapping speech (barge-in), acoustic echo cancellation (AEC), silence handling, hangup drain, and concurrency limits. [Global API reference (`doc.vuilabs.ai`)](https://doc.vuilabs.ai/api-reference/realtime-interpretation/?referralCode=gh_interpret) · [Mainland China (`simultrans.lunalabs.cn/api`)](https://simultrans.lunalabs.cn/api)
