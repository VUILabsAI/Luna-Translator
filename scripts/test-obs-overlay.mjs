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
      console.log(`PASS: ${surface}`);
    } finally {
      await page.close();
    }
  }
} finally {
  await browser.close();
}
