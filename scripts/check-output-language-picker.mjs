// After npm run build, run node scripts/check-output-language-picker.mjs.
import { chromium, expect } from '@playwright/test'
import { preview } from 'vite'

const server = await preview({ root: 'web', preview: { host: '127.0.0.1', port: 0 } })
try {
  const browser = await chromium.launch({ executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE })
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, locale: 'en' })
    await page.addInitScript(() => localStorage.setItem('consumer_access_token', 'picker-fixture'))
    const targetLanguages = ['zh', 'en', 'de', 'fr', 'ja', 'ko', 'tr', 'sw']
    const provider = {
      id: 'aliyun', ready: true, sourceLanguages: ['zh', 'en'],
      targetLanguages, audioTargetLanguages: targetLanguages.filter(code => code !== 'sw'),
    }
    await page.route('**/api/**', route => {
      const path = new URL(route.request().url()).pathname
      const json = path === '/api/config' ? { community: true, defaultProvider: provider.id, providers: [provider] }
        : path === '/api/s2st-health' ? { available: true } : {}
      return route.fulfill({ json })
    })
    await page.goto(server.resolvedUrls.local[0])
    const trigger = page.getByRole('button', { name: 'Output language', exact: true })
    await trigger.tap()
    const last = page.getByRole('option', { name: /^(?:Ki)?Swahili · Captions only$/i })
    const english = page.getByRole('option', { name: 'English · Captions and audio', exact: true })
    await page.evaluate(() => document.fonts.ready)
    async function checkLabel(option) {
      await option.evaluate(el => el.scrollIntoView({ block: 'center' }))
      await expect(option).toBeInViewport({ ratio: 1 })
      const label = option.locator('em')
      expect(await label.evaluate(el => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(0)
      const name = await option.getAttribute('aria-label')
      expect(await label.innerText()).toBe(name.replace(' · ', '\n'))
    }
    await checkLabel(english)
    await checkLabel(last)
    await page.addStyleTag({ content: '[role="option"] em, [role="option"] small { font-size: 24px !important; line-height: 1.5 !important; }' })
    await checkLabel(english)
    await checkLabel(last)
    await last.tap()
    await expect(last).toHaveAttribute('aria-selected', 'true')
    await expect(english).toHaveAttribute('aria-selected', 'true')
    await english.tap()
    await page.keyboard.press('Escape')
    await trigger.tap()
    await expect(last).toBeFocused()
    await expect(last).toBeInViewport({ ratio: 1 })
  } finally {
    await browser.close()
  }
} finally {
  await server.close()
}
