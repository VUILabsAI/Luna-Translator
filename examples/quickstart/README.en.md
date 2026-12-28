# Go API Quickstart — Luna interpretation v3

[中文](README.md) · English

> **Positioning (B2B / Developer Backend Integration Sample)**: This CLI is designed for enterprises and developers embedding simultaneous interpretation directly into their own backend services via `X-API-Key`, bypassing the community workspace UI. See [`solutions/`](../../solutions/README.en.md) for scenario architectures.

This CLI calls the VUI Labs Realtime Interpretation v3 API directly — **[Global / Overseas API Reference (`doc.vuilabs.ai`)](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret)** ([Global Console / Get API Key](https://www.vuilabs.ai?referralCode=gh_interpret)) or **[Mainland China API Reference (`doc.vuilabs.cn`)](https://doc.vuilabs.cn/api-reference/live-translate/)**. It streams a WAV file in real time, prints translation segments, and optionally saves translated speech in a preset voice. It does not require the community backend or enable voice cloning.

| Route | Endpoint and credential |
|---|---|
| This example: interpretation v3 (Global / Overseas) | Set `VUILABS_WS_BASE_URL=wss://api.vuilabs.ai` (`wss://api.vuilabs.ai/v1/interpret/stream`); the handshake uses `X-API-Key` from `VUILABS_API_KEY`. Get an API key at [www.vuilabs.ai](https://www.vuilabs.ai?referralCode=gh_interpret) and see [`doc.vuilabs.ai`](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret). |
| This example: interpretation v3 (Mainland China, default) | `wss://api.vuilabs.cn/v1/interpret/stream` when `VUILABS_WS_BASE_URL` is unset; uses `X-API-Key` from `VUILABS_API_KEY`. See [`doc.vuilabs.cn`](https://doc.vuilabs.cn/api-reference/live-translate/). |
| Existing community provider adapter | Uses `LUNA_WS_URL` and `Authorization: Bearer`; see the [community protocol](../../docs/providers.en.md). This example does not change that adapter. Do not mix credentials or endpoints. |

## Run it

Install Go 1.26.11 or newer. From the repository root, convert a Chinese recording you are authorized to send to a standard RIFF WAV with mono, 16 kHz PCM16. The example accepts up to 14 minutes; start with a few seconds. Live calls send the recording to the v3 service and require an API key for the target region with interpretation access and available quota (outside Mainland China, also set `export VUILABS_WS_BASE_URL="wss://api.vuilabs.ai"`). Set `VUILABS_API_KEY` through a local secret manager or protected environment variable. Do not put it in command-line arguments or commit it.

```sh
mkdir -p output
ffmpeg -i /path/to/original.m4a -ac 1 -ar 16000 -c:a pcm_s16le output/input.wav
go -C examples/quickstart run . -input ../../output/input.wav -source zh -target en -text-only
```

For speech output, confirm a v3 preset voice ID using the voice catalog ([Global](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret#list-voices) · [Mainland China](https://doc.vuilabs.cn/api-reference/live-translate/#音色目录查询)). The start message sends `tts_backend: "lunasi-tts-sc"` for preset voices, as required by the Global v3 API. The command below uses `michael` as an example. Choose a file that does not already exist.

```sh
go -C examples/quickstart run . -input ../../output/input.wav -source zh -target en -voice michael -output ../../output/translated.wav
```

Translations go to stdout. The `request_id` and diagnostics go to stderr. Keep the ID to check usage after an interruption ([Global](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret#metering-quota-grace-period-and-usage-query) · [Mainland China](https://doc.vuilabs.cn/api-reference/live-translate/#用量额度与中断)). Authentication, quota, connection, and synthesis failures return a nonzero exit status. Failed synthesis does not save a partial WAV, and the CLI does not automatically resend audio.

## Verify without a key

```sh
go -C examples/quickstart test -race ./...
```

The tests use a local mock WebSocket to check the protocol and error handling. They do not call the live API or consume quota. Go may download dependencies on the first run.
