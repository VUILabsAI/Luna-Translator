// Run after npm run build with node scripts/check-landscape-controls.mjs.
import { chromium, expect } from '@playwright/test'
import { preview } from 'vite'

const server = await preview({ root: 'web', preview: { host: '127.0.0.1', port: 0 } })
try {
  const browser = await chromium.launch({
    executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE,
    args: ['--use-fake-device-for-media-stream', '--use-fake-ui-for-media-stream'],
  })
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 844 }, locale: 'en', isMobile: true, hasTouch: true })
    await page.addInitScript(() => localStorage.setItem('consumer_access_token', 'offline-fixture'))
    const provider = { id: 'luna', ready: true, sourceLanguages: ['zh', 'en'], targetLanguages: ['zh', 'en'], audioTargetLanguages: ['zh', 'en'] }
    const conversationAuto = { version: 1, enabled: true, supportedProviders: ['luna'], supportedLanguages: ['zh', 'en'] }
    await page.route('**/api/**', route => {
      const path = new URL(route.request().url()).pathname
      const json = path === '/api/config' ? { community: true, defaultProvider: provider.id, providers: [provider], conversationAuto }
        : path === '/api/s2st-health' ? { available: true }
        : path.endsWith('/ws/session') ? { provider: provider.id, ticket: 'fixture', sessionId: 'cs-test' } : {}
      return route.fulfill({ json })
    })
    await page.routeWebSocket('**/*', ws => ws.onMessage(data => {
      if (typeof data !== 'string') return
      const message = JSON.parse(data)
      if (message.type === 'start') {
        const conversation = { ...message.conversation, revision: 1 }
        ws.send(JSON.stringify({ type: 'session_started', conversation, startedAtMs: Date.now(), timeLimitMs: 600000 }))
        for (const targetLanguage of message.targetLanguages) ws.send(JSON.stringify({ type: 'state', state: 'ready', targetLanguage }))
      }
    }))
    await page.goto(server.resolvedUrls.local[0])
    await page.getByRole('button', { name: 'Conversation', exact: true }).click()
    await page.locator('.canary-quick-start').click()
    await page.locator('.ai-consent-dialog .is-primary').click()
    await expect(page.getByTestId('conversation-auto-bar')).toBeVisible()
    const pause = page.getByRole('button', { name: 'Pause', exact: true })
    const done = page.getByRole('button', { name: 'Done', exact: true })
    for (const [width, height] of [[568, 320], [844, 390], [390, 844]]) {
      await page.setViewportSize({ width, height })
      const landscape = width > height
      const source = page.locator('.community-live-source')
      if (landscape) {
        await expect(source).toBeVisible()
        await expect(source).toHaveText('Microphone')
        await expect(page.locator('input[type=file]')).toBeDisabled()
      } else {
        await expect(source).toBeHidden()
        await expect(page.locator('.community-audio-input')).toBeVisible()
      }
      const navigation = [page.locator('.showcase-back'), page.locator('button.realtime-showcase-menu')]
      for (const control of [pause, done, ...(landscape ? navigation : [])]) {
        await expect(control).toBeInViewport({ ratio: 1 })
        await expect(control).toBeEnabled()
        if (landscape) {
          const box = await control.boundingBox()
          expect(box.width).toBeGreaterThanOrEqual(44)
          expect(box.height).toBeGreaterThanOrEqual(44)
        }
      }
    }
  } finally {
    await browser.close()
  }
} finally {
  await server.close()
}
