# Third-party notices

Luna Translator application code is Apache-2.0. Dependencies and fonts retain their own licenses. This inventory comes from non-development entries in package-lock.json, including optional platform packages; available LICENSE/NOTICE texts from the generation host are copied to licenses/. Platform binaries are installed from npm for the destination platform and carry their upstream license. Fontsource Noto Sans SC, Noto Serif SC and Poppins, including the Welcome Noto Serif subset, use SIL OFL-1.1.

| Package | Version | License |
|---|---|---|
| @bufbuild/protobuf | 1.10.1 | (Apache-2.0 AND BSD-3-Clause) |
| @fontsource-variable/noto-sans-sc | 5.3.0 | OFL-1.1 |
| @fontsource-variable/noto-serif-sc | 5.3.0 | OFL-1.1 |
| @fontsource/poppins | 5.3.0 | OFL-1.1 |
| @livekit/mutex | 1.1.1 | Apache-2.0 |
| @livekit/protocol | 1.52.1 | Apache-2.0 |
| @types/dom-mediacapture-record | 1.0.22 | MIT |
| @volcengine/rtc | 4.69.1 | BSD-3-Clause |
| ansi-regex | 5.0.1 | MIT |
| ansi-styles | 4.3.0 | MIT |
| camelcase | 5.3.1 | MIT |
| cliui | 6.0.0 | ISC |
| color-convert | 2.0.1 | MIT |
| color-name | 1.1.4 | MIT |
| decamelize | 1.2.0 | MIT |
| dijkstrajs | 1.0.3 | MIT |
| emoji-regex | 8.0.0 | MIT |
| eventemitter3 | 4.0.7 | MIT |
| events | 3.3.0 | MIT |
| find-up | 4.1.0 | MIT |
| get-caller-file | 2.0.5 | ISC |
| is-fullwidth-code-point | 3.0.0 | MIT |
| jose | 6.2.14 | MIT |
| livekit-client | 2.23.0 | Apache-2.0 |
| locate-path | 5.0.0 | MIT |
| loglevel | 1.9.2 | MIT |
| machina | 7.0.1 | MIT |
| p-limit | 2.3.0 | MIT |
| p-locate | 4.1.0 | MIT |
| p-try | 2.2.0 | MIT |
| path-exists | 4.0.0 | MIT |
| pngjs | 5.0.0 | MIT |
| qrcode | 1.5.4 | MIT |
| react | 19.2.8 | MIT |
| react-dom | 19.2.8 | MIT |
| require-directory | 2.1.1 | MIT |
| require-main-filename | 2.0.0 | ISC |
| rxjs | 7.8.2 | Apache-2.0 |
| scheduler | 0.27.0 | MIT |
| sdp | 3.2.2 | MIT |
| sdp-transform | 2.15.0 | MIT |
| set-blocking | 2.0.0 | ISC |
| string-width | 4.2.3 | MIT |
| strip-ansi | 6.0.1 | MIT |
| tslib | 2.8.1 | 0BSD |
| typed-emitter | 2.1.0 | MIT |
| web-vitals | 5.3.0 | Apache-2.0 |
| webrtc-adapter | 9.0.6 | BSD-3-Clause |
| which-module | 2.0.1 | ISC |
| wrap-ansi | 6.2.0 | MIT |
| y18n | 4.0.3 | ISC |
| yargs | 15.4.1 | MIT |
| yargs-parser | 18.1.3 | ISC |

Go dependencies:

- github.com/gorilla/websocket v1.5.4-0.20240701034025-d67f41855da4, BSD-2-Clause (licenses/gorilla-websocket.txt).
- golang.org/x/net v0.63.0, BSD-3-Clause (licenses/golang-x-net.txt).

Linux community client Rust dependencies (full 186-crate resolved inventory in `linux/THIRD_PARTY_NOTICES.md` and upstream license/copyright texts in `linux/THIRD_PARTY_LICENSES.txt`, generated from `linux/Cargo.lock`): direct dependencies (`base64`, `clap`, `futures-util`, `gtk4`, `libc`, `reqwest`, `serde`, `serde_json`, `thiserror`, `tokio`, `tokio-tungstenite`, `url`, `zeroize`) and their Linux x86_64 transitive dependency graph use permissive licenses (`MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unicode-3.0`, `CDLA-Permissive-2.0`, `MPL-2.0`, `Zlib`, `CC0-1.0`, and `Apache-2.0 AND ISC` for `ring`). The optional `r-efi` crate present in `Cargo.lock` is multi-licensed `MIT OR Apache-2.0 OR LGPL-2.1-or-later` and is not linked into the Linux x86_64 build. On Linux desktops, `luna-community-linux` dynamically links system `libgtk-4-1` (`LGPL-2.1+`), and `luna-audio-helper` / `luna-community-linux` optionally load `libpulse-simple.so.0` (`LGPL-2.1+`), `libgtk4-layer-shell.so.0` (`MIT`), and `libX11.so.6` (`MIT/X11`) at runtime via `dlopen`.

Windows community client Rust dependencies (full 156-crate resolved inventory in `windows/THIRD_PARTY_NOTICES.md` and upstream license/copyright texts in `windows/THIRD_PARTY_LICENSES.txt`, generated from `windows/Cargo.lock` for `x86_64-pc-windows-msvc`): direct dependencies (`base64`, `clap`, `futures-util`, `reqwest`, `serde`, `serde_json`, `thiserror`, `tokio`, `tokio-tungstenite`, `url`, `windows`, `windows-core`, `zeroize`) and their entire Windows x86_64 transitive dependency graph use permissive licenses (`MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `BSL-1.0`, `ISC`, `Unicode-3.0`, `CDLA-Permissive-2.0`, `Zlib`, `Unlicense`, and `Apache-2.0 AND ISC` for `ring`). No GPL, AGPL, or LGPL crates are linked; desktop rendering uses built-in Windows Direct2D/DirectWrite/Win32 system APIs.

Luna product images and application assets were supplied with the application source. This license grants no endorsement or trademark rights; deployments should identify themselves as independently operated.
