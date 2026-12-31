// Run after npm ci: node scripts/test-obs-overlay.mjs
// Uses synthetic WebSocket events and never connects to a translation provider.
import { readFile } from "node:fs/promises";
import { chromium, expect } from "@playwright/test";

const surfaces = [
  "../backend/community/overlay.html",
  "../solutions/livestream/obs-overlay/index.html",
];

const browser = await chromium.launch({
  executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE || undefined,
});

try {
  for (const surface of surfaces) {
    const page = await browser.newPage();
    try {
      const html = await readFile(new URL(surface, import.meta.url), "utf8");
      await page.route("http://overlay.test/**", (request) =>
        request.fulfill({ status: 200, contentType: "text/html", body: html }),
      );
      let socket;
      await page.routeWebSocket("ws://overlay.test/ws/overlay?**", (ws) => { socket = ws; });
      const openOverlay = async (query) => {
        socket = undefined;
        await page.goto(`http://overlay.test/?token=synthetic${query}`);
        await expect.poll(() => Boolean(socket)).toBe(true);
      };

      const lines = page.locator(".translation-line");
      const drafts = page.locator(".caption-item.draft");
      const status = page.locator("#status-text");
      const send = (ev) => socket.send(JSON.stringify(ev));

      const stage = page.locator("#stage");
      await page.clock.install({ time: new Date("2026-01-01T00:00:00Z") });
      await page.clock.pauseAt(new Date("2026-01-01T00:01:00Z"));
      for (const query of ["", "&fontSize=&maxLines=%20&fadeSec="]) {
        await openOverlay(query);
        for (const text of ["One", "Two", "Three"]) {
          send({ type: "translation_done", segmentId: text, text });
        }
        await expect(lines).toHaveText(["Two", "Three"]);
        await expect(lines.last()).toHaveCSS("font-size", "34px");
        await page.clock.fastForward(17_999);
        await expect(stage).not.toHaveClass(/faded/);
        await page.clock.fastForward(1);
        await expect(stage).toHaveClass(/faded/);
      }

      await openOverlay("&showSource=0&fadeSec=0&maxLines=3");

      send({ type: "translation_done", segmentId: "first", text: "First line" });
      await expect(lines).toHaveText(["First line"]);

      send({ type: "translation_update", text: " First line " });
      send({ type: "state", state: "error" });
      await expect(status).toHaveText("Session failed · Waiting");
      await expect(lines).toHaveText(["First line"]);
      await expect(drafts).toHaveCount(0);

      send({ type: "translation_done", segmentId: "repeat", text: "First line" });
      send({ type: "state", state: "finished" });
      await expect(status).toHaveText("Session finished · Waiting");
      await expect(lines).toHaveText(["First line"]);
      await expect(drafts).toHaveCount(0);

      send({ type: "translation_update", text: "First line\nSecond line" });
      await expect(lines).toHaveText(["First line", "Second line"]);
      await expect(drafts).toHaveCount(1);
      send({ type: "translation_done", segmentId: "second", text: "First line\nSecond line" });
      await expect(lines).toHaveText(["First line", "Second line"]);
      await expect(drafts).toHaveCount(0);
      await page.clock.fastForward(18_000);
      await expect(stage).not.toHaveClass(/faded/);

      // session_started clears a stuck error status banner and resets captions.
      const statusPill = page.locator("#status");
      send({ type: "state", state: "error" });
      await expect(status).toHaveText("Session failed · Waiting");
      await expect(statusPill).toHaveClass(/error/);
      await expect(statusPill).toHaveClass(/visible/);
      send({ type: "session_started", sessionId: "s-fresh", targetLanguages: ["en"] });
      await expect(status).toHaveText("OBS Overlay · Live");
      await expect(statusPill).not.toHaveClass(/error/);
      await expect(statusPill).not.toHaveClass(/visible/);
      await expect(lines).toHaveCount(0);

      // Concurrent sessions cannot overwrite or fail an active livestream overlay.
      send({ type: "translation_delta", sessionId: "s-fresh", targetLanguage: "en", text: "Primary live" });
      send({ type: "session_started", sessionId: "s-other", targetLanguages: ["fr"] });
      send({ type: "translation_delta", sessionId: "s-other", targetLanguage: "fr", text: "Leaked other" });
      send({ type: "state", sessionId: "s-other", state: "error" });
      await expect(lines).toHaveText(["Primary live"]);
      await expect(statusPill).not.toHaveClass(/error/);

      // Terminal states (cancelled, disconnected, timeout) update status and release the session lock.
      send({ type: "state", sessionId: "s-fresh", state: "cancelled" });
      await expect(status).toHaveText("Session cancelled · Waiting");
      send({ type: "session_started", sessionId: "s-disc", targetLanguages: ["en"] });
      send({ type: "state", sessionId: "s-disc", state: "disconnected" });
      await expect(status).toHaveText("Source disconnected · Waiting");
      send({ type: "session_started", sessionId: "s-to", targetLanguages: ["en"] });
      send({ type: "state", sessionId: "s-to", state: "timeout" });
      await expect(status).toHaveText("Session timed out · Waiting");
      await expect(statusPill).toHaveClass(/error/);

      // Multilingual deltas without ?lang= must never merge across languages into one string.
      await openOverlay("&showSource=0&fadeSec=0&maxLines=2");
      send({ type: "session_started", sessionId: "m1", targetLanguages: ["en", "fr"] });
      send({ type: "translation_delta", sessionId: "m1", targetLanguage: "en", text: "Hello" });
      send({ type: "translation_delta", sessionId: "m1", targetLanguage: "fr", text: "Bonjour" });
      send({ type: "translation_delta", sessionId: "m1", targetLanguage: "en", text: " world" });
      send({ type: "translation_delta", sessionId: "m1", targetLanguage: "fr", text: " le monde" });
      await expect(lines).toHaveText(["Hello world", "Bonjour le monde"]);

      // With several languages, a source line stays with the translation of the same sentence.
      const rows = () => page.locator(".caption-item").evaluateAll((items) => items.map((item) => (
        ["source-line", "translation-line"].map((name) => item.querySelector(`.${name}`)?.textContent || "").join(" | ")
      )));
      const say = (n, language) => send({ type: "translation_done", sessionId: "m2", targetLanguage: language, segmentId: `t${n}`, segmentText: `${language} ${n}` });
      const hear = (n) => send({ type: "source_done", sessionId: "m2", targetLanguage: "en", segmentId: `s${n}`, segmentText: `source ${n}` });
      for (const [languages, maxLines, expected] of [
        [["en", "fr"], 2, ["source 2 | en 2", " | fr 2"]],
        [["en", "fr"], 4, ["source 1 | en 1", " | fr 1", "source 2 | en 2", " | fr 2"]],
        [["en", "fr", "de"], 2, ["source 2 | fr 2", " | de 2"]],
      ]) {
        await openOverlay(`&fadeSec=0&maxLines=${maxLines}`);
        send({ type: "session_started", sessionId: "m2", targetLanguages: languages });
        for (const n of [1, 2]) {
          hear(n);
          for (const language of languages) say(n, language);
        }
        await expect.poll(rows).toEqual(expected);
      }

      // ?lang=fr and ?sessionId=s-pin strictly filter client-side events too.
      await openOverlay("&showSource=0&fadeSec=0&lang=fr&sessionId=s-pin");
      send({ type: "translation_delta", sessionId: "s-other", targetLanguage: "fr", text: "Wrong session" });
      send({ type: "translation_delta", sessionId: "s-pin", targetLanguage: "en", text: "Wrong lang" });
      send({ type: "translation_delta", sessionId: "s-pin", targetLanguage: "fr", text: "Salut" });
      await expect(lines).toHaveText(["Salut"]);

      // Reconnecting resets stream state before replay so deltas are never duplicated.
      await openOverlay("&showSource=0&fadeSec=0&maxLines=2");
      send({ type: "overlay_connected" });
      send({ type: "session_started", sessionId: "r1", targetLanguages: ["en"] });
      send({ type: "translation_delta", sessionId: "r1", targetLanguage: "en", text: "Hello" });
      send({ type: "translation_delta", sessionId: "r1", targetLanguage: "en", text: " world" });
      await expect(lines).toHaveText(["Hello world"]);
      // Simulate real WebSocket drop, backoff reconnect, and replay without session_started.
      const prevSocket = socket;
      socket = undefined;
      prevSocket.close();
      await page.clock.fastForward(1_000);
      await expect.poll(() => Boolean(socket)).toBe(true);
      send({ type: "overlay_connected" });
      send({ type: "translation_delta", sessionId: "r1", targetLanguage: "en", text: "Hello" });
      send({ type: "translation_delta", sessionId: "r1", targetLanguage: "en", text: " world" });
      await expect(lines).toHaveText(["Hello world"]);

      // A corrected segment replaces the forced segments it retires instead of joining them.
      await openOverlay("&fadeSec=0&maxLines=4");
      const sources = page.locator(".source-line");
      const done = (segmentId, segmentText, text, replaceSegmentIds) =>
        send({ type: "source_done", sessionId: "cap", segmentId, segmentText, text, replaceSegmentIds });
      send({ type: "session_started", sessionId: "cap", targetLanguages: ["en"] });
      done("old", "Before.", "Before.");
      done("seg-cap1", "Alpha beta,", "Alpha beta,");
      done("seg-cap2", "gamma,", "Alpha beta, gamma,");
      done("seg", "gamut. Delta.", "Alpha beta, gamut. Delta.", ["seg-cap2"]);
      await expect(sources).toHaveText(["Before.", "Alpha beta,", "gamut. Delta."]);
      // A correction can also drop a segment without adding text.
      done("next-cap1", "One two,", "One two,");
      done("next-cap2", "three", "One two, three");
      done("next", undefined, "One two,", ["next-cap2"]);
      await expect(sources).toHaveText(["Before.", "Alpha beta,", "gamut. Delta.", "One two,"]);
      // Without segment text, a corrected line is still added, even if it ends like the line before it.
      await openOverlay("&fadeSec=0&maxLines=4");
      send({ type: "session_started", sessionId: "cap", targetLanguages: ["en"] });
      done("a", "Yes, sir.", "Yes, sir.");
      done("b-cap1", "Wait a second,", "Wait a second,");
      done("b", undefined, "Oh! Yes, sir.", ["b-cap1"]);
      await expect(sources).toHaveText(["Yes, sir.", "Oh! Yes, sir."]);
      // Text of the lines that stay is not repeated in the corrected line.
      done("c-cap1", "Alpha beta,", "Oh! Yes, sir. Alpha beta,");
      done("c", undefined, "Oh! Yes, sir. Alpha gamma", ["c-cap1"]);
      await expect(sources).toHaveText(["Yes, sir.", "Oh! Yes, sir.", "Alpha gamma"]);

      // Continuous Luna-style delta streams must be tail-clamped instead of growing unbounded.
      await openOverlay("&showSource=0&fadeSec=0&maxLines=1");
      send({ type: "session_started", sessionId: "luna-long", targetLanguages: ["en"] });
      for (let i = 0; i < 40; i++) {
        send({ type: "translation_delta", sessionId: "luna-long", targetLanguage: "en", text: `word${String(i).padStart(2, "0")} ` });
      }
      send({ type: "translation_delta", sessionId: "luna-long", targetLanguage: "en", text: "tail-end." });
      const clampedText = await lines.first().textContent();
      expect(clampedText).toContain("tail-end.");
      expect(clampedText).not.toContain("word00");
      expect(clampedText.length).toBeLessThanOrEqual(110);

      // CJK continuous deltas are also bounded by visual width units while preserving the tail.
      send({ type: "state", sessionId: "luna-long", state: "finished" });
      send({ type: "session_started", sessionId: "luna-cjk", targetLanguages: ["zh"] });
      send({ type: "translation_delta", sessionId: "luna-cjk", targetLanguage: "zh", text: "开头文字" + "测".repeat(80) + "最新结尾" });
      await expect(lines.first()).toContainText("最新结尾");
      const clampedCjk = await lines.first().textContent();
      expect(clampedCjk).not.toContain("开头文字");
      expect(Array.from(clampedCjk).length).toBeLessThanOrEqual(55);

      // Arabic and Urdu translations read right to left, also when they start with a Latin word.
      // Other lines take their direction from their own text.
      await openOverlay("&fadeSec=0&maxLines=1");
      for (const [language, text, direction] of [
        ["ar", "يبدأ الاجتماع الساعة 10:30، في القاعة B12.", "rtl"],
        ["ar", "OpenAI أطلقت نموذج GPT-4.", "rtl"],
        ["ur", "میٹنگ 10:30 بجے کمرہ B12 میں شروع ہوگی۔", "rtl"],
        ["ur", "OpenAI نے GPT-4 ماڈل جاری کیا۔", "rtl"],
        ["fr", "La réunion commence à 10 h 30, salle B12.", "ltr"],
      ]) {
        send({ type: "session_started", sessionId: `dir-${language}`, targetLanguages: [language] });
        send({ type: "source_delta", sessionId: `dir-${language}`, targetLanguage: language, text: "The meeting starts at 10:30." });
        send({ type: "translation_delta", sessionId: `dir-${language}`, targetLanguage: language, text });
        await expect(lines).toHaveText([text]);
        await expect(lines).toHaveCSS("direction", direction);
        await expect(page.locator(".source-line")).toHaveCSS("direction", "ltr");
        send({ type: "state", sessionId: `dir-${language}`, state: "finished" });
      }

      console.log(`PASS: ${surface}`);
    } finally {
      await page.close();
    }
  }
} finally {
  await browser.close();
}
