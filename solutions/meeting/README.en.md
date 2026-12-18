# Meeting interpretation

[Solutions index](../README.en.md) · [中文](README.md)

## Out-of-the-Box (Consumer & Self-Hosted Single-Stream Workflow)

The public community edition provides live captions and translated speech from one microphone, WAV stream, or macOS `ScreenCaptureKit` capture (Zoom / Teams / Meet / Tencent Meeting), plus CH↔EN turn-taking on one device. Multi-party RTC meetings are part of the official product (subject to environment and account access) and are disabled in the community edition. [Historical open-source scope](../../docs/archive/open-source-plan.md) · [Official product links](../../README.md#official-web-app-and-product-pages)

1. Start the community Web app and open Quick Start (use the [lecture WAV](../classroom/sample-zh.wav) as a sample presenter track), or run the macOS client to capture meeting audio directly.
2. Run the default simulation mode to verify captions, history saving, and replay; then configure a community backend provider for live translation.
3. Verify the language pair, caption/audio correctness, and final segment delivery after stopping.

[Deployment guide](../../docs/deployment.md) · [Runnable single-stream v3 example](../classroom/README.en.md) · [Community verification scope](../../docs/validation.md)

## Enterprise Integration Architecture (B2B Multi-Party RTC + v3 API)

Meeting SaaS platforms and custom RTC backends can call the simultaneous interpreting v3 WebSocket API from their media/application servers:

1. **Per-speaker track isolation**: Ingest each speaker's raw track on your server and **keep synthesized translated audio strictly separated from source input tracks** so translated speech never feeds back into recognition.
2. **Backend-held credentials**: Keep `X-API-Key` on your server (never in attendee clients) and open isolated v3 sessions for active speaker streams.
3. **Listener-routed fanout**: Distribute bilingual captions and translated speech tracks by each participant's target language. Verify join/leave transitions, listener language switching, long-session rollover, and concurrency before production launch.

[Global API reference (`doc.vuilabs.ai`)](https://doc.vuilabs.ai/api-reference/realtime-interpretation/?referralCode=gh_interpret) · [Mainland China (`simultrans.lunalabs.cn/api`)](https://simultrans.lunalabs.cn/api) · [Go v3 Quickstart](../../examples/quickstart/README.en.md)
