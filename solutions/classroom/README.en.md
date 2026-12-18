# Classroom and lecture interpretation

[Solutions index](../README.en.md) · [中文](README.md)

## Out-of-the-Box (Consumer & Self-Hosted)

- **Individual learners & attendees**: Use the official Luna apps directly or run the self-hosted community edition (Web / macOS `ScreenCaptureKit` / iOS / Android) in solo mode for live bilingual captions and translated speech.
- **Upcoming community capability**: Zero-install 1-to-N QR-code multilingual broadcast rooms are tracked in [Issue #57](https://github.com/VUILabsAI/Luna-Translator/issues/57).

## Enterprise Integration (B2B v3 API & Go Quickstart)

EdTech platforms, university classrooms, and conferences can ingest a presenter's audio stream into interpretation v3 from their backend and broadcast captions/speech to students or venue displays. Use the runnable CLI example below to verify a single presenter track:

### Run the example

Install Go 1.26.10 or newer. Set `VUILABS_API_KEY` in your environment (outside Mainland China, also export `VUILABS_WS_BASE_URL=wss://api.vuilabs.ai` per the [Global API Reference](https://doc.vuilabs.ai/api-reference/realtime-interpretation/?referralCode=gh_interpret)). The included [Mandarin lecture WAV](sample-zh.wav) is synthesized at 16 kHz mono PCM16. See [Go Quickstart](../../examples/quickstart/README.en.md).

From the repository root, first verify text translation output:

```sh
go -C examples/quickstart run . -input ../../solutions/classroom/sample-zh.wav -source zh -target en -text-only
```

Run the following commands from the same directory for translated speech. `michael` is an example preset voice. Use a voice ID listed by the API and choose an output file that does not yet exist. [Voice lookup (Global)](https://doc.vuilabs.ai/api-reference/realtime-interpretation/?referralCode=gh_interpret#list-voices) · [Mainland China (`simultrans.lunalabs.cn/api`)](https://simultrans.lunalabs.cn/api)

```sh
mkdir -p output
go -C examples/quickstart run . -input ../../solutions/classroom/sample-zh.wav -source zh -target en -voice michael -output ../../output/classroom-zh-en.wav
```

On success you get translated text, a `request_id` on standard error, and `output/classroom-zh-en.wav` from the second invocation. The clip explains how sound travels through air; exact wording may vary. [Usage and interrupted sessions (Global)](https://doc.vuilabs.ai/api-reference/realtime-interpretation/?referralCode=gh_interpret#metering-quota-grace-period-and-usage-query) · [Mainland China (`simultrans.lunalabs.cn/api`)](https://simultrans.lunalabs.cn/api)

### Live v3 results

The same lecture clip completed in text-only and preset-voice modes. Both returned identical English text, and the speech run produced a 7.76-second WAV. [English translation](translation-en.txt) · [English speech](translation-en.wav) · [Validation record](validation.md#live-v3-validation)

### Verify without a key & architecture notes

```sh
go -C examples/quickstart test -race ./...
```

The tests use a local mock WebSocket to verify protocol handling and failures without calling a live model. For a full class, keep the `X-API-Key` on your server, ingest the presenter track, and distribute the returned results by listener language. Plan session rollover and finalization around the API's session length and concurrency limits. [Global API reference (`doc.vuilabs.ai`)](https://doc.vuilabs.ai/api-reference/realtime-interpretation/?referralCode=gh_interpret) · [Mainland China (`simultrans.lunalabs.cn/api`)](https://simultrans.lunalabs.cn/api)
