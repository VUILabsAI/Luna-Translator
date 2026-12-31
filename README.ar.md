<p align="center">
  <img src="docs/assets/luna-logo-rounded.svg" alt="LunaLingo: Live Translation" width="88" />
</p>

<h1 align="center">LunaLingo: Live Translation</h1>

<p align="center"><sub>الأسماء السابقة: <strong>Luna Translator</strong> / <strong>Luna 同传</strong> / <strong>Luna翻译</strong>.</sub></p>

<p align="center"><strong>صُمّم ليكون أسرع منتج للترجمة الفورية في العالم: الأسرع والأدق والأكثر جاهزية لمختلف السيناريوهات</strong>، من تطوير VUI Labs (<strong>LunaLingo</strong>). ترجمة نصية مباشرة ثنائية اللغة، وكلام مترجم في الوقت الفعلي، وحل مفتوح المصدر شامل لكل السيناريوهات على Web وiOS وmacOS وLinux وWindows وAndroid، مع قياس أداء شفاف على <a href="benchmarks/README.md">FLEURS &amp; RealSI (xCOMET · MetricX-24)</a>.</p>

<!-- rankings:hero:start -->
<!-- أُنشئ بواسطة scripts/readme-badges.mjs. للتحديث عدّل docs/rankings.json وأعد تشغيل البرنامج النصي. -->
<p align="center">
  <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/daily?language=TypeScript" alt="إنجاز Trendshift الرسمي · الترتيب اليومي لـ TypeScript" width="260" /></a>
  <br />
  <sub><a href="#التصنيفات">المركز الأول في 16 موضوعًا على GitHub في مجال ترجمة الكلام · اعرض كل التصنيفات ←</a></sub>
</p>
<!-- rankings:hero:end -->

<p align="center">
  <a href="https://simultrans.vuilabs.ai/welcome/en/?utm_source=github"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-welcome-ar-dark.svg" /><img src="docs/assets/badges/cta-welcome-ar.svg" alt="الموقع الرسمي ←" height="40" /></picture></a>&nbsp;
  <a href="https://apps.apple.com/us/app/lunalingo-live-translation/id6851758132"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-appstore-ar-dark.svg" /><img src="docs/assets/badges/cta-appstore-ar.svg" alt="نزّله من App Store" height="40" /></picture></a>&nbsp;
  <a href="https://play.google.com/store/apps/details?id=ai.vuilabs.simultrans"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-googleplay-ar-dark.svg" /><img src="docs/assets/badges/cta-googleplay-ar.svg" alt="احصل عليه من Google Play" height="40" /></picture></a>&nbsp;
  <a href="https://simultrans.lunalabs.cn/api/downloads/macos/latest"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-macos-ar-dark.svg" /><img src="docs/assets/badges/cta-macos-ar.svg" alt="نزّل ملف DMG لنظام macOS" height="40" /></picture></a>&nbsp;
  <a href="https://simultrans.vuilabs.ai/api/downloads/android/intl/latest"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-android-ar-dark.svg" /><img src="docs/assets/badges/cta-android-ar.svg" alt="نزّل ملف APK لنظام Android (عالمي)" height="40" /></picture></a>&nbsp;
  <a href="#التثبيت-والبدء-السريع"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-docker-ar-dark.svg" /><img src="docs/assets/badges/cta-docker-ar.svg" alt="استضافة ذاتية (Docker)" height="40" /></picture></a>
</p>

<p align="center">
  <a href="https://simultrans.vuilabs.ai/welcome/en/?utm_source=github">الموقع العالمي (vuilabs.ai)</a> · <a href="https://simultrans.lunalabs.cn/welcome/?lang=zh-CN&amp;utm_source=github">الصين (lunalabs.cn)</a> · <strong>iOS</strong> (<a href="https://apps.apple.com/us/app/lunalingo-live-translation/id6851758132">الولايات المتحدة</a> · <a href="https://apps.apple.com/hk/app/lunalingo-live-translation/id6851758132">هونغ كونغ</a> · <a href="https://apps.apple.com/cn/app/id6806330215">البر الرئيسي الصيني</a>)<br />
  <a href="https://github.com/VUILabsAI/Luna-Translator/releases/latest">الإصدارات (v0.3.4)</a> · <a href="benchmarks/README.md">قياسات الأداء</a> · <a href="https://github.com/VUILabsAI/Luna-Translator/discussions/95">النقاشات</a> · <a href="solutions/classroom/translation-en.wav?raw=true">عينة صوتية</a> · <a href="examples/quickstart/README.en.md">Go API</a><br />
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.de.md">Deutsch</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.tr.md">Türkçe</a> · العربية
</p>

## تحدّث، ترجم، استمع

*In Real-time, one voice, every language.*

يتيح Luna Translator متابعة المحاضرات والعروض التقديمية والمحادثات وجهًا لوجه دون أن تقف اللغة حاجزًا. يعرض التطبيق النص الأصلي والترجمة معًا، ويُسمعك الترجمة صوتيًا، ويحفظ الجلسات لتعيد الاستماع إليها وتشاركها.

يضم هذا المستودع واجهة ويب يمكنك استضافتها على خادمك، وخادمًا خلفيًا (backend) مكتوبًا بلغة Go، وتطبيقات المجتمع الأصلية لأنظمة iOS (SwiftUI) وmacOS (`LunaCommunityMac` مع التقاط صوت النظام عبر ScreenCaptureKit وترجمة نصية عائمة ثنائية اللغة) وLinux (خدمة خلفية `luna-community-daemon`/CLI وعميل GTK4 مع التقاط صوت النظام عبر PipeWire/PulseAudio/WSLg وترجمة نصية عائمة) وWindows (خدمة خلفية `luna-community-daemon.exe`/CLI وعميل Win32/Direct2D مع التقاط صوت النظام عبر WASAPI Process Loopback وترجمة نصية عائمة) وAndroid (Kotlin + Jetpack Compose). ولا يحتاج التشغيل إلى معالج رسوميات (GPU) محلي، لأن التعرف على الكلام والترجمة تتولاهما خدمات خارجية تضبطها أنت (OpenAI Realtime API بمفتاحك الخاص BYOK، أو Google Gemini Live API بمفتاحك الخاص BYOK، أو Luna API، أو Model Studio). وتتوفر واجهة الويب بالصينية المبسطة والإنجليزية والألمانية والإندونيسية والتركية.

> [!TIP]
> **هل تريد البدء فورًا دون Docker ودون مفاتيح API خاصة بك؟** استخدم التطبيقات الرسمية: **متجر App Store لنظام iOS** ([الولايات المتحدة](https://apps.apple.com/us/app/lunalingo-live-translation/id6851758132) · [هونغ كونغ](https://apps.apple.com/hk/app/lunalingo-live-translation/id6851758132) · [البر الرئيسي الصيني](https://apps.apple.com/cn/app/id6806330215)) · [**ملف DMG لنظام macOS**](https://simultrans.lunalabs.cn/api/downloads/macos/latest) · **Android** ([**Google Play**](https://play.google.com/store/apps/details?id=ai.vuilabs.simultrans) · [**ملف APK (عالمي)**](https://simultrans.vuilabs.ai/api/downloads/android/intl/latest) · [البر الرئيسي الصيني](https://simultrans.lunalabs.cn/api/downloads/android/latest) · [التحقق من بصمة SHA-256](README.md#official-android-apk-verification))، أو زُر [**الموقع الرسمي (vuilabs.ai)**](https://simultrans.vuilabs.ai/welcome/en/?utm_source=github). أما إن أردت تشغيله على خادمك، فتابع القراءة.

## التثبيت والبدء السريع

ثبّت [Docker Compose](https://docs.docker.com/compose/install/) ثم شغّل الأوامر التالية. وتجد كذلك حزمًا جاهزة في صفحة [الإصدارات](https://github.com/VUILabsAI/Luna-Translator/releases/latest).

```sh
git clone https://github.com/VUILabsAI/Luna-Translator.git
cd Luna-Translator
# بدء سريع بصور GHCR جاهزة لعدة معماريات:
docker compose -f compose.yaml -f compose.images.yaml up -d
# أو ابنِ محليًا من الشيفرة المصدرية: sh ./start.sh
```

على نظام Windows شغّل `./start.ps1` في PowerShell من جذر المستودع. ثم افتح <http://localhost:8088> وسجّل الدخول بكلمة مرور مساحة العمل التي تظهر عند التشغيل.

يبدأ التطبيق افتراضيًا في وضع المحاكاة، فتستطيع تجربة السجل والمشاركة بترجمات نموذجية جاهزة دون مفتاح API. وللترجمة الفعلية انسخ `.env.example` إلى `.env` واضبط `DEMO_MODE=false`، ثم أدخل **`LUNA_API_KEY`** وهو الخيار المفضّل ([Luna Public API](https://simultrans.lunalabs.cn/api): حصة مجانية من الترجمة الفورية تقارب 10 دقائق عند التسجيل، و14 لغة إدخال و19 لغة إخراج منها الكانتونية المنطوقة، وكلمات مفتاحية للمصطلحات، واكتشاف النشاط الصوتي VAD اختياريًا)، أو `OPENAI_API_KEY` / `GEMINI_API_KEY`، ثم أعد تشغيل التطبيق. التفاصيل في [دليل النشر](docs/deployment.md) و[إعداد المزوّدين (بالإنجليزية)](docs/providers.en.md). ولقياسات الأداء عبر واجهات API متعددة ومجموعات بيانات التقييم المفتوحة راجع [Issue #90](https://github.com/VUILabsAI/Luna-Translator/issues/90).

لربط واجهة API للترجمة الفورية (`X-API-Key`) مباشرة، راجع **[توثيق الواجهة العالمي (`doc.vuilabs.ai`)](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret)** (دولي · [لوحة التحكم العالمية / احصل على مفتاح API](https://www.vuilabs.ai?referralCode=gh_interpret)) أو **[توثيق الواجهة في البر الرئيسي الصيني (`doc.vuilabs.cn`)](https://doc.vuilabs.cn/api-reference/live-translate/)**، ودليل [البدء السريع بواجهة Go API](examples/quickstart/README.en.md) بالإنجليزية. ويتصل إصدار المجتمع المستضاف ذاتيًا بخدمة Luna عبر مصادقة Bearer.

## العروض التجريبية والتنزيلات

| المنتج | الروابط |
|---|---|
| إصدار المجتمع | [عرض تجريبي للويب (MP4)](docs/assets/community-web-demo.mp4?raw=true) · [iOS (بالإنجليزية)](ios/README.en.md) · [macOS (بالإنجليزية)](macos/README.en.md) · [Linux (بالإنجليزية)](linux/README.en.md) · [Windows (بالإنجليزية)](windows/README.en.md) · [Android (بالإنجليزية)](android/README.en.md) |
| مثال ترجمة حقيقي | [الصوت الصيني الأصلي](solutions/classroom/sample-zh.wav?raw=true) · [الترجمة الإنجليزية المنطوقة](solutions/classroom/translation-en.wav?raw=true) · [نص الترجمة الإنجليزية](solutions/classroom/translation-en.txt) |
| الخدمة الرسمية | [الموقع العالمي (vuilabs.ai)](https://simultrans.vuilabs.ai/welcome/en/?utm_source=github) · [موقع الصين (lunalabs.cn)](https://simultrans.lunalabs.cn/welcome/?lang=zh-CN&utm_source=github) · متجر App Store لنظام iOS ([الولايات المتحدة](https://apps.apple.com/us/app/lunalingo-live-translation/id6851758132) · [هونغ كونغ](https://apps.apple.com/hk/app/lunalingo-live-translation/id6851758132) · [البر الرئيسي الصيني](https://apps.apple.com/cn/app/id6806330215)) · [عرض مباشر على iPhone (MP4)](docs/assets/official-ios-live-demo.mp4?raw=true) |
| تطبيقات سطح المكتب وAndroid الرسمية | [Google Play](https://play.google.com/store/apps/details?id=ai.vuilabs.simultrans) · [ملف APK لنظام Android (عالمي)](https://simultrans.vuilabs.ai/api/downloads/android/intl/latest) · [ملف APK لنظام Android (البر الرئيسي الصيني)](https://simultrans.lunalabs.cn/api/downloads/android/latest) · [ملف DMG لنظام macOS](https://simultrans.lunalabs.cn/api/downloads/macos/latest) |

## خارطة الطريق

يتطور Luna Translator ليصبح **حلًا مفتوح المصدر شاملًا للترجمة الفورية في كل السيناريوهات**، مبنيًا حول نواة بث (streaming) بلغة Go لا ترتبط بنموذج بعينه (`/ws/translate`). الأولويات ومصادر الطلب وكل الـ Issues موجودة في [خارطة الطريق الشاملة (بالإنجليزية)](docs/roadmap.md).

| الأولوية | السيناريو / المجال | المتاح والمخطط | الـ Issues |
|---|---|---|---|
| **صدر** | الويب وiOS وmacOS وLinux وWindows وAndroid وOBS وقياسات الأداء | تطبيقات المجتمع الستة كلها (ومنها التقاط صوت النظام عبر ScreenCaptureKit على macOS وPipeWire/PulseAudio/WSLg على Linux وWASAPI Process Loopback على Windows مع الترجمة النصية العائمة، وتطبيق Android Compose)، وحد مقطع 45 ثانية للصوت المتواصل ([#100](https://github.com/VUILabsAI/Luna-Translator/pull/100))، وطبقة OBS `/overlay` (مع فواصل البث [#105](https://github.com/VUILabsAI/Luna-Translator/pull/105))، وتصدير SRT/WebVTT ثنائي المسار ([#92](https://github.com/VUILabsAI/Luna-Translator/pull/92)، [#108](https://github.com/VUILabsAI/Luna-Translator/pull/108))، والبحث في السجل والقفز إلى توقيت محدد في `input.wav` ([#89](https://github.com/VUILabsAI/Luna-Translator/pull/89)، [#107](https://github.com/VUILabsAI/Luna-Translator/pull/107))، وصور Docker لعدة معماريات، وأداة سطر أوامر لقياس الأداء على `FLEURS`/`RealSI` (`xCOMET`·`MetricX-24`) ([#106](https://github.com/VUILabsAI/Luna-Translator/pull/106)). | — |
| **P0** | النموذج ونواة البث | **Gemini Live (BYOK)** (**صدر** في [#64](https://github.com/VUILabsAI/Luna-Translator/pull/64))، و**مسار معالجة محلي بالكامل** (Whisper/SenseVoice مع نموذج لغوي محلي وKokoro/Piper TTS)، واكتشاف النشاط الصوتي TEN/Silero VAD، وترجمة نصية بلا اهتزاز، وقياس زمن التأخير. | [#46](https://github.com/VUILabsAI/Luna-Translator/issues/46)، [#55](https://github.com/VUILabsAI/Luna-Translator/issues/55) |
| **P0** | [الاجتماعات والمكالمات](solutions/calls/README.en.md) و[البث عبر OBS](solutions/livestream/README.en.md) والتطبيقات | ميكروفون افتراضي (BlackHole / VB-CABLE / PipeWire)، و**طبقة OBS Browser Source** تصمد أمام الأعطال (`/overlay` **صدرت** في [#45](https://github.com/VUILabsAI/Luna-Translator/issues/45))، وتصدير SRT/VTT (**صدر** في [#92](https://github.com/VUILabsAI/Luna-Translator/pull/92))، وإضافة Chrome (صوت علامة التبويب وترجمة نصية ثنائية اللغة). | [#49](https://github.com/VUILabsAI/Luna-Translator/issues/49)، [#45](https://github.com/VUILabsAI/Luna-Translator/issues/45)، [#77](https://github.com/VUILabsAI/Luna-Translator/issues/77)، [#56](https://github.com/VUILabsAI/Luna-Translator/issues/56)، [#42](https://github.com/VUILabsAI/Luna-Translator/issues/42) |
| **P1** | [المحاضرات (واحد إلى كثيرين)](solutions/classroom/README.en.md) والمحادثات والملاحظات واستنساخ الصوت | بث برمز QR للمستمعين في المتصفح، ووضع محادثة بشاشة مقسومة مع التعرف التلقائي على اللغة (Auto-LID)، وتمييز المتحدثين وملاحظات للجلسات بالذكاء الاصطناعي، والحفاظ على صوت المتحدث / استنساخ الصوت، ومسار صوت منفصل في OBS، وحزم Homebrew / F-Droid. | [#57](https://github.com/VUILabsAI/Luna-Translator/issues/57)، [#58](https://github.com/VUILabsAI/Luna-Translator/issues/58)، [#59](https://github.com/VUILabsAI/Luna-Translator/issues/59)، [#50](https://github.com/VUILabsAI/Luna-Translator/issues/50)، [#60](https://github.com/VUILabsAI/Luna-Translator/issues/60)، [#61](https://github.com/VUILabsAI/Luna-Translator/issues/61)، [#62](https://github.com/VUILabsAI/Luna-Translator/issues/62) |

## التصنيفات

<!-- rankings:records:start -->
<!-- أُنشئ بواسطة scripts/readme-badges.mjs. للتحديث عدّل docs/rankings.json وأعد تشغيل البرنامج النصي. -->

### الإنجازات الرسمية

شارات إنجاز رسمية موثّقة ومستضافة على [صفحة الإنجازات الرسمية في Trendshift](https://trendshift.io/repositories/379533#achievements).

| المرتبة | التاريخ (UTC) | الشارة | القائمة |
|---:|---|---|---|
| **#1** | 2026-11-29 | <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/daily?language=TypeScript" alt="Trendshift اليومي · TypeScript · إنجاز رسمي" width="230" /></a> | Trendshift اليومي · TypeScript · إنجاز رسمي |
| **#6** | [الأسبوع 49 من 2026](https://trendshift.io/weekly/2026/49?language=TypeScript) | <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/weekly?language=TypeScript" alt="Trendshift الأسبوعي · TypeScript · إنجاز رسمي" width="230" /></a> | Trendshift الأسبوعي · TypeScript · إنجاز رسمي |
| **#12** | 2026-11-29 | <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/daily" alt="Trendshift اليومي · كل اللغات · إنجاز رسمي" width="230" /></a> | Trendshift اليومي · كل اللغات · إنجاز رسمي |

### تصنيفات الرواج المباشرة

أفضل المراتب الموثّقة من لقطات مباشرة لقوائم Trendshift وGitHub Trending اليومية والأسبوعية (مرتّبة حسب المركز، قوائم كل اللغات أولًا ثم الأحدث).

| المرتبة | التاريخ (UTC) | الشارة | القائمة |
|---:|---|---|---|
| **#1** | 2026-12-13 00:30:10 | <a href="https://trendshift.io/"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/trendshift-daily-all-1-dark.svg" /><img src="docs/assets/badges/rankings/trendshift-daily-all-1.svg" alt="Trendshift daily · all languages #1" width="255" height="44" /></picture></a> | Trendshift اليومي · كل اللغات |
| **#1** | 2026-12-14 00:35:14 | <a href="https://trendshift.io/weekly?language=TypeScript"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/trendshift-weekly-typescript-1-dark.svg" /><img src="docs/assets/badges/rankings/trendshift-weekly-typescript-1.svg" alt="Trendshift weekly · TypeScript #1" width="255" height="44" /></picture></a> | Trendshift الأسبوعي · TypeScript |
| **#1** | 2026-11-27 01:33:34 | <a href="https://trendshift.io/?language=TypeScript"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/trendshift-daily-typescript-1-dark.svg" /><img src="docs/assets/badges/rankings/trendshift-daily-typescript-1.svg" alt="Trendshift daily · TypeScript #1" width="255" height="44" /></picture></a> | Trendshift اليومي · TypeScript |
| **#4** | 2026-11-30 05:35:15 | <a href="https://trendshift.io/weekly"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/trendshift-weekly-all-4-dark.svg" /><img src="docs/assets/badges/rankings/trendshift-weekly-all-4.svg" alt="Trendshift weekly · all languages #4" width="255" height="44" /></picture></a> | Trendshift الأسبوعي · كل اللغات |

### تصنيفات المواضيع

أفضل المراتب الموثّقة في مواضيع GitHub المتعلقة بترجمة الكلام، مرتبة حسب إجمالي عدد النجوم.

| المرتبة | التاريخ (UTC) | الشارة | القائمة |
|---:|---|---|---|
| **#1** | 2026-12-10 04:46:11 | <a href="https://github.com/topics/ai-translator?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-ai-translator-1-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-ai-translator-1-ar.svg" alt="#1 ترتيب المستودع في مترجم بالذكاء الاصطناعي · مواضيع GitHub · حسب عدد النجوم" width="255" height="60" /></picture></a> | موضوع GitHub · ai-translator |
| **#1** | 2026-12-09 18:30:56 | <a href="https://github.com/topics/voice-translator?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-voice-translator-1-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-voice-translator-1-ar.svg" alt="#1 ترتيب المستودع في مترجم صوتي · مواضيع GitHub · حسب عدد النجوم" width="255" height="60" /></picture></a> | موضوع GitHub · voice-translator |
| **#1** | 2026-12-09 18:30:50 | <a href="https://github.com/topics/simultaneous-interpreting?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-simultaneous-interpreting-1-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-simultaneous-interpreting-1-ar.svg" alt="#1 ترتيب المستودع في الترجمة الشفهية الفورية · مواضيع GitHub · حسب عدد النجوم" width="255" height="60" /></picture></a> | موضوع GitHub · simultaneous-interpreting |
| **#1** | 2026-12-09 18:30:48 | <a href="https://github.com/topics/openai-realtime?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-openai-realtime-1-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-openai-realtime-1-ar.svg" alt="#1 ترتيب المستودع في OpenAI Realtime · مواضيع GitHub · حسب عدد النجوم" width="255" height="60" /></picture></a> | موضوع GitHub · openai-realtime |
| **#1** | 2026-12-09 18:30:47 | <a href="https://github.com/topics/meeting-translator?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-meeting-translator-1-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-meeting-translator-1-ar.svg" alt="#1 ترتيب المستودع في مترجم الاجتماعات · مواضيع GitHub · حسب عدد النجوم" width="255" height="60" /></picture></a> | موضوع GitHub · meeting-translator |
| **#1** | 2026-12-09 18:30:45 | <a href="https://github.com/topics/live-translate?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-live-translate-1-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-live-translate-1-ar.svg" alt="#1 ترتيب المستودع في ترجمة مباشرة · مواضيع GitHub · حسب عدد النجوم" width="255" height="60" /></picture></a> | موضوع GitHub · live-translate |
| **#1** | 2026-12-09 18:30:44 | <a href="https://github.com/topics/audio-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-audio-translation-1-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-audio-translation-1-ar.svg" alt="#1 ترتيب المستودع في ترجمة الصوت · مواضيع GitHub · حسب عدد النجوم" width="255" height="60" /></picture></a> | موضوع GitHub · audio-translation |
| **#1** | 2026-12-09 09:26:11 | <a href="https://github.com/topics/speech-to-speech?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-speech-to-speech-1-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-speech-to-speech-1-ar.svg" alt="#1 ترتيب المستودع في من كلام إلى كلام · مواضيع GitHub · حسب عدد النجوم" width="255" height="60" /></picture></a> | موضوع GitHub · speech-to-speech |
| **#1** | 2026-12-06 14:35:57 | <a href="https://github.com/topics/translation-api?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-translation-api-1-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-translation-api-1-ar.svg" alt="#1 ترتيب المستودع في واجهة API للترجمة · مواضيع GitHub · حسب عدد النجوم" width="255" height="60" /></picture></a> | موضوع GitHub · translation-api |
| **#1** | 2026-12-06 14:35:56 | <a href="https://github.com/topics/voice-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-voice-translation-1-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-voice-translation-1-ar.svg" alt="#1 ترتيب المستودع في الترجمة الصوتية · مواضيع GitHub · حسب عدد النجوم" width="255" height="60" /></picture></a> | موضوع GitHub · voice-translation |
| **#1** | 2026-12-06 00:25:44 | <a href="https://github.com/topics/simultaneous-interpretation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-simultaneous-interpretation-1-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-simultaneous-interpretation-1-ar.svg" alt="#1 ترتيب المستودع في الترجمة الفورية · مواضيع GitHub · حسب عدد النجوم" width="255" height="60" /></picture></a> | موضوع GitHub · simultaneous-interpretation |
| **#1** | 2026-12-06 00:25:42 | <a href="https://github.com/topics/live-captions?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-live-captions-1-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-live-captions-1-ar.svg" alt="#1 ترتيب المستودع في الترجمة النصية المباشرة · مواضيع GitHub · حسب عدد النجوم" width="255" height="60" /></picture></a> | موضوع GitHub · live-captions |
| **#1** | 2026-11-29 00:05:40 | <a href="https://github.com/topics/live-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-live-translation-1-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-live-translation-1-ar.svg" alt="#1 ترتيب المستودع في الترجمة المباشرة · مواضيع GitHub · حسب عدد النجوم" width="255" height="60" /></picture></a> | موضوع GitHub · live-translation |
| **#1** | 2026-11-28 05:01:00 | <a href="https://github.com/topics/simultaneous-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-simultaneous-translation-1-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-simultaneous-translation-1-ar.svg" alt="#1 ترتيب المستودع في الترجمة المتزامنة · مواضيع GitHub · حسب عدد النجوم" width="255" height="60" /></picture></a> | موضوع GitHub · simultaneous-translation |
| **#1** | 2026-11-28 00:05:41 | <a href="https://github.com/topics/real-time-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-real-time-translation-1-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-real-time-translation-1-ar.svg" alt="#1 ترتيب المستودع في الترجمة في الوقت الفعلي · مواضيع GitHub · حسب عدد النجوم" width="255" height="60" /></picture></a> | موضوع GitHub · real-time-translation |
| **#1** | 2026-11-26 08:45:54 | <a href="https://github.com/topics/speech-to-speech-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-speech-to-speech-translation-1-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-speech-to-speech-translation-1-ar.svg" alt="#1 ترتيب المستودع في الترجمة من كلام إلى كلام · مواضيع GitHub · حسب عدد النجوم" width="255" height="60" /></picture></a> | موضوع GitHub · speech-to-speech-translation |
| **#2** | 2026-12-06 14:37:45 | <a href="https://github.com/topics/realtime-translator?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-realtime-translator-2-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-realtime-translator-2-ar.svg" alt="#2 ترتيب المستودع في مترجم فوري · مواضيع GitHub · حسب عدد النجوم" width="255" height="44" /></picture></a> | موضوع GitHub · realtime-translator |
| **#2** | 2026-12-06 14:35:55 | <a href="https://github.com/topics/bilingual-subtitles?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-bilingual-subtitles-2-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-bilingual-subtitles-2-ar.svg" alt="#2 ترتيب المستودع في الترجمة النصية ثنائية اللغة · مواضيع GitHub · حسب عدد النجوم" width="255" height="44" /></picture></a> | موضوع GitHub · bilingual-subtitles |
| **#5** | 2026-11-29 00:05:44 | <a href="https://github.com/topics/speech-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-speech-translation-5-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-speech-translation-5-ar.svg" alt="#5 ترتيب المستودع في ترجمة الكلام · مواضيع GitHub · حسب عدد النجوم" width="255" height="44" /></picture></a> | موضوع GitHub · speech-translation |
| **#13** | 2026-12-09 18:30:56 | <a href="https://github.com/topics/voice-cloning?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-voice-cloning-13-ar-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-voice-cloning-13-ar.svg" alt="#13 ترتيب المستودع في استنساخ الصوت · مواضيع GitHub · حسب عدد النجوم" width="255" height="44" /></picture></a> | موضوع GitHub · voice-cloning |

البيانات المصدرية في [docs/rankings.json](docs/rankings.json). [صيانة التصنيفات](docs/rankings.md) (بالصينية)
<!-- rankings:records:end -->

## المجتمع والترخيص

استخدم [نقاشات GitHub (Benchmark Hub #95)](https://github.com/VUILabsAI/Luna-Translator/discussions/95) لمشاركة قياسات أداء النماذج وتجارب الاستخدام، ونرحب ببلاغات الأخطاء والاقتراحات عبر [GitHub Issues](https://github.com/VUILabsAI/Luna-Translator/issues). التفاصيل في [دليل المساهمة](CONTRIBUTING.md) و[ملاحظات الأمان](SECURITY.md).

### سجل النجوم (Star History)

<a href="https://www.star-history.com/#VUILabsAI/Luna-Translator&amp;Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=VUILabsAI/Luna-Translator&amp;type=Date&amp;theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=VUILabsAI/Luna-Translator&amp;type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=VUILabsAI/Luna-Translator&amp;type=Date" />
  </picture>
</a>

شيفرة التطبيق مرخّصة بموجب [Apache License 2.0](LICENSE)، وتخضع الاعتماديات (dependencies) للتراخيص المذكورة في [إشعارات الأطراف الثالثة](THIRD_PARTY_NOTICES.md). وتجد أدلة أكثر تفصيلًا ومعلومات عن الميزات في [ملف README الإنجليزي](README.md).

## التواصل التجاري والأعمال

للشراكات المؤسسية، وحلول واجهة API للأعمال (B2B)، والنشر الخاص، والاستفسارات التجارية:

- **البريد الإلكتروني**: [chenwei@vuilabs.ai](mailto:chenwei@vuilabs.ai)
- **WeChat** (امسح رمز QR):

<p>
  <img src="docs/assets/business-contact-wechat-qr.png" alt="رمز QR لتطبيق WeChat للتواصل التجاري" width="160" />
</p>
