# Contributing

Use focused pull requests against the community repository (`VUILabsAI/Luna-Translator`). Keep changes scoped to the component you are fixing and verify locally before opening a PR.

## Repository Layout

| Path | Role | Module / Package Name |
|---|---|---|
| `backend/` | Community Go server (`community/`), shared core (`core/`), and provider adapters (`providers/`) | Go module `simultrans` |
| `web/` | Self-hosted React 19 + Vite workspace UI and Docker Nginx bundle | `simultrans-web` |
| `packages/core/` | Shared protocol types, language tables, and text/audio state helpers | `@simultrans/core` |
| `packages/ui-shared/` | Shared Web realtime hooks, audio capture/replay, and IndexedDB history storage | `@simultrans/ui-shared` |
| `macos/` | Native SwiftUI macOS client, `ScreenCaptureKit` helper, and floating captions | `LunaCommunityMac` / `LunaAudioHelper` |
| `ios/` | Native SwiftUI iOS client (`LunaCommunity.xcodeproj`) | `LunaCommunity` |
| `android/` | Native Kotlin + Jetpack Compose Android client and foreground audio service | `ai.vuilabs.luna.community` |
| `benchmarks/` | Open simultaneous interpreting evaluation framework (`FLEURS`, `RealSI`, `CoVoST 2`) and CLI scripts | — |
| `solutions/` | Scenario guides (classroom, livestream, meeting, calls), standalone OBS overlay, and sample WAVs | — |
| `examples/quickstart/` | Standalone Go Quickstart examples for the public v3 WebSocket API | — |
| `docs/` | Architecture, deployment, provider setup, validation records, roadmap, and [`docs/archive/`](docs/archive/README.md) (`v0.1.x`) | — |
| `scripts/` | Repository verification, badge generation, and license inventory scripts | — |

> **Naming note:** `simultrans`, `LunaCommunity`, and `luna-translator` reflect historical module and package identifiers across components; do not rename existing package/module identifiers unless explicitly scoped.

## Local Build & Verification

### Web, Shared Workspaces & Benchmarks (Node.js 22+)

```sh
npm ci
npm run build
npm run typecheck
npm test
```

`npm test` runs the Web Vitest suite (`web`) and the benchmark CLI unit tests (`benchmarks/scripts/run-benchmark.test.mjs`).

### Go Backend & Quickstart

```sh
go -C backend test -race ./...
go -C examples/quickstart test -race ./...
```

### Native Clients (Optional by Platform)

- **macOS** (macOS host):
  ```sh
  swift build --package-path macos
  swift test --package-path macos --filter 'LunaAudioCoreTests|LunaCommunityMacTests'
  ```
- **iOS** (macOS host with Xcode):
  ```sh
  xcodebuild -project ios/LunaCommunity.xcodeproj -scheme LunaCommunity \
    -destination 'generic/platform=iOS Simulator' CODE_SIGNING_ALLOWED=NO build
  ```
- **Android** (JDK 21):
  ```sh
  (cd android && ./gradlew testDebugUnitTest assembleDebug)
  ```

## Repository Gate Scripts

Run the relevant gate checks before pushing:

```sh
# Required for every PR: verifies no secrets, private configs, or model weights are included
python3 scripts/check-public-content.py

# Required if modifying README ranking blocks or docs/rankings.json
node scripts/readme-badges.mjs --check

# Required if modifying backend/community/overlay.html or solutions/livestream/obs-overlay/index.html
node scripts/test-obs-overlay.mjs

# Run after changing runtime npm dependencies in package.json / package-lock.json
node scripts/third-party-notices.mjs
```

See [docs/validation.md](docs/validation.md) for the full CI baseline and historical verification records.

## Live Provider Tests & Public Safety

- Ordinary CI uses deterministic offline fixtures; no model credentials or internal infrastructure are needed.
- Live model tests require explicit opt-in with your own account/keys, must use synthetic or properly licensed audio, and may incur provider charges.
- **Never commit** API keys, deployment passwords, private user recordings, third-party copyrighted benchmark audio archives, or model weights.
- Security vulnerabilities should be reported privately per [SECURITY.md](SECURITY.md) rather than opened as public issues.
