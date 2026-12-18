# 社区版验收记录

## 当前持续验证基线（v0.3.x）

当前主干通过 [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) 对四端社区版与公开评测工具执行自动化回归验证；早期 `v0.1.x` 阶段历史立项与发布说明已归档至 [`docs/archive/`](archive/README.md)。

| 验证范围 | 自动化命令 / 检查项 |
|---|---|
| Web 与共享工作区 | `npm ci`、`npm run build --workspace web`、`npm test`（Web Vitest 单元测试 + `benchmarks/scripts/run-benchmark.test.mjs`） |
| Go 后端与示例 | `go -C backend test -race ./...`、`go -C examples/quickstart test -race ./...` |
| 容器与健康检查 | `docker compose config --quiet`、`docker compose up --build -d --wait`、`curl --fail http://localhost:8088/health` |
| OBS 透明字幕源 | `node scripts/test-obs-overlay.mjs`（校验内置页与独立参考页字节一致及前端渲染） |
| iOS 社区客户端 | `xcodebuild -project ios/LunaCommunity.xcodeproj -scheme LunaCommunity -destination 'generic/platform=iOS Simulator' CODE_SIGNING_ALLOWED=NO build` |
| macOS 社区客户端 | `swift build --package-path macos`、`swift test --package-path macos --filter 'LunaAudioCoreTests\|LunaCommunityMacTests'` |
| Android 社区客户端 | `(cd android && ./gradlew testDebugUnitTest assembleDebug)` |
| 公开内容与徽章门禁 | `python3 scripts/check-public-content.py`、`node scripts/readme-badges.mjs --check` |

发行包抽检工作流仍可通过 [`.github/workflows/release-smoke.yml`](../.github/workflows/release-smoke.yml) 手动触发复测；真实麦克风长时负载、多浏览器音频权限及实机声学回声仍按场景单独验收，四端规划见 [全场景同声传译路线图](roadmap.zh-CN.md)。

## v0.1.1

2026-11-23 验证了公开发行包和听课 Go Quickstart。ZIP、tar.gz 均从 GitHub 下载并通过 SHA-256 校验。两个包的 Quickstart 测试通过，ZIP 还实跑了国内同传 v3。[发行包](https://github.com/VUILabsAI/Luna-Translator/releases/tag/v0.1.1) · [v3 验收记录](../solutions/classroom/validation.md)

在独立 Ubuntu runner 上，从公开 tar.gz 解压并运行 `./start.sh`。Compose 启动、`/health` 和 `/ready` 均通过。Chromium 用启动时生成的密码登录，上传讲座 WAV，显示模拟字幕并归档。第二个浏览器会话重新登录后从服务端加载记录，并确认译音播放进度推进。运行结束时清理了验收容器和数据卷。[发行包验收](https://github.com/VUILabsAI/Luna-Translator/actions/runs/45176274584)

后续版本可在 **Actions → Release package smoke test → Run workflow** 输入发行标签复测。[验收工作流](../.github/workflows/release-smoke.yml)

## v0.1.0

日期：2026-10-30。验证对象是独立社区仓库的 Web / Go 后端；不代表官方产品部署、移动端或模型本体的发布。

### 可复现的离线检查

| 检查 | 结果 |
|---|---|
| Node 22，`npm ci` | 通过，公开 npm 源及锁定依赖 |
| `npm run build` | TypeScript 与 Vite 生产构建通过 |
| `npm test` | 5 个文件、80 项测试通过 |
| Go 1.26.10，`go -C backend test -race ./...` | 通过；鉴权、持久化、分享快照/撤销、音频、协议与完成顺序 |
| `npm audit` | 全部依赖 0 个已知漏洞（当日查询） |
| `govulncheck ./...` | 无已知漏洞；已升级至 Go 1.26.10 |
| `scripts/check-public-content.py` | 已通过；另用仓库外私有配置进行精确凭据排除检查 |
| 第三方声明 | 锁文件中的非开发依赖及可用许可证，含字体 OFL 与 Gorilla BSD |

构建仍有大块 JavaScript 和字体重复导入的性能提示，不影响构建；后续可按需拆分。

### 真实外部服务

使用维护者私有配置与合成测试语音，不发布密钥、账号工作空间、测试音频或原始日志。默认 CI 跳过真实模型测试，不消耗社区模型额度。

- Luna 公共 API：中译英、英译中，收到真实译文及 PCM 译音。
- 百炼 ASR：中文与英文输入均收到非空原文。
- 百炼 `text-embedding-v4`：真实向量与相似度评分通过；这是整段近似配对，未验收逐句精确语义对齐。
- 社区后端完整链路：鉴权 → 实时输入 → ASR/译文/译音 → 归档 WAV → 历史 → 分享 → 公开音频读取；两个方向均通过。
- 完成顺序回归：翻译结束早于 ASR 时，必须等 ASR、音频和归档完成后才向浏览器结束会话，避免丢末句。

可选复测：设置自己的私有环境及 `COMMUNITY_LIVE_TEST=1`、`LUNA_TEST_PCM` 后运行 `go -C backend test ./community -run TestLiveEndToEnd -v -count=1`。输入是单声道 16 kHz PCM16 原始字节；可用 `TEST_SOURCE_LANG=en TEST_TARGET_LANG=zh` 验证反向。仅使用有权提交给服务商的音频。

### 容器与浏览器

本机为 macOS / Apple Silicon，Docker 中运行 Linux arm64；Chrome 实际交互。

- 默认模拟模式：工作区登录、WAV 输入、固定示例字幕、提示音、完成、历史与分享通过；页面持续显示模拟标识。
- 真实模式：合成中文 WAV 完整显示三句原译文，归档原音频 6.10 秒、译音约 5.84 秒，浏览器播放有进度且媒体无错误。
- 分享：创建前告知内容范围；独立页面读取原译文及音频；撤销后原链接显示失效。
- 重建/重启容器后，工作区登录、历史与分享数据仍可读取。
- 麦克风权限未能在该浏览器会话取得可用采集；已检查设备引导。未验证真人麦克风、扬声器回声、耳机路由和跨浏览器长会话；没有向外部模型发送本机麦克风音频。

- 双向对话：中文首轮 → 停止收尾 → 切换英语一方 → 英文反向 → 完成；两轮文字均保留，历史刷新后有两路原音与两路译音，中文译音 4.8 秒并成功播放。
- 响应式：Chrome 375 × 812 视口检查布局、滚动、回放控件；已补充手机最小字号。桌面和手机截图由维护者留档，未将含测试会话的媒体放入发行包。
- 控制台：未发现应用脚本异常；该浏览器存在翻译扩展自身的菜单错误（来源 chrome-extension），不属于应用脚本。
- 全新归档：从 Git 源码归档解压至空目录，使用新数据卷和不同端口运行 `./start.sh`，两个容器健康；默认仅有 demo 提供方，登录后的历史为空，不依赖本地模型密钥。
- 公开 Linux amd64 CI 已通过：[候选代码检查](https://github.com/VUILabsHub/Luna-Translator/actions/runs/41009654155)，包括正常 BuildKit 容器构建与 HTTP 健康检查。后续提交状态见 [Actions](https://github.com/VUILabsHub/Luna-Translator/actions)。
- 本机 arm64 构建曾遇 Docker Hub 连接超时，使用本机网络代理和 Docker 传统构建器完成复测；代理不属于社区默认依赖。公开 CI 使用标准 Compose / BuildKit，无私有镜像、密钥或公司网络。

### 发行边界

Apache-2.0 适用于本仓库应用代码；模型、训练数据与内部推理服务不分发。单工作区共享数据，非多租户服务。Windows 脚本尚未在 Windows 实机执行，移动端源码和多人会议不在本版。远程麦克风需要部署者配置有效 HTTPS。真实模型需要自行申请账号与密钥。
