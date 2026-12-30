// After npm run build, run node scripts/check-community-audio-input.mjs.
import { chromium, expect } from '@playwright/test'
import { preview } from 'vite'

const server = await preview({ root: 'web', preview: { host: '127.0.0.1', port: 0 } })
try {
  const browser = await chromium.launch({ executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE })
  try {
    const page = await browser.newPage({ viewport: { width: 320, height: 568 }, isMobile: true, hasTouch: true, locale: 'en' })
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
    const audio = page.locator('.community-audio-input')
    const input = audio.locator('input[type=file]')
    const name = 'workshop_session_20261230_093000_track01_english_interpretation_original_audio_export_001.wav'
    await input.setInputFiles({ name, mimeType: 'audio/wav', buffer: Buffer.from('invalid') })
    const alert = audio.getByRole('alert')
    await expect(alert).toContainText(name)
    await page.evaluate(() => document.fonts.ready)
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(320)
    await expect(alert).toBeInViewport({ ratio: 1 })
    await expect(alert).toContainText('Not a WAV file')
    const source = audio.getByRole('combobox', { name: 'Audio input' })
    await source.selectOption('microphone')
    await source.press('Tab')
    await expect(input).toBeFocused()
    await expect(input).toHaveAccessibleName('Choose WAV')
    const [chooser] = await Promise.all([page.waitForEvent('filechooser'), input.press('Enter')])
    // One 16-bit mono sample at 16 kHz.
    const buffer = Buffer.from('524946462600000057415645666d74201000000001000100803e0000007d00000200100064617461020000000100', 'hex')
    await chooser.setFiles({ name, mimeType: 'audio/wav', buffer })
    await expect(audio.getByRole('status')).toContainText('Ready')
    await expect(input).toHaveValue('')
    await expect(input).toHaveAccessibleDescription(new RegExp(name))
    await expect(input).toHaveAccessibleName('Replace WAV')
    await input.setInputFiles({ name: 'new.wav', mimeType: 'audio/wav', buffer })
    await expect(audio.getByRole('status')).toContainText('new.wav')
    await expect(audio).not.toContainText(name)
  } finally {
    await browser.close()
  }
} finally {
  await server.close()
}

