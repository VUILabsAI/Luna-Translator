// After npm run build, run node scripts/check-community-wav-recovery.mjs.
import { chromium, expect } from '@playwright/test'
import { preview } from 'vite'

const invalid = Buffer.from('not a wave')
// One 16-bit mono sample at 16 kHz.
const valid = Buffer.from('524946462600000057415645666d74201000000001000100803e0000007d00000200100064617461020000000100', 'hex')

async function checkRecovery(browser, url, conversation) {
  const page = await browser.newPage({ viewport: { width: 390, height: 844 }, locale: 'en', isMobile: true })
  await page.addInitScript(() => {
    localStorage.setItem('consumer_access_token', 'offline-fixture')
    const read = File.prototype.arrayBuffer
    File.prototype.arrayBuffer = function () {
      if (this.name !== 'slow.wav') return read.call(this)
      return new Promise(resolve => { window.finishRead = () => resolve(new ArrayBuffer(0)) })
    }
  })
  const provider = {
    id: 'luna', ready: true, sourceLanguages: ['zh', 'en'],
    targetLanguages: ['zh', 'en'], audioTargetLanguages: ['zh', 'en'],
  }
  let attempts = 0
  await page.route('**/api/**', route => {
    const path = new URL(route.request().url()).pathname
    if (path.endsWith('/ws/session')) {
      attempts++
      return route.fulfill({ status: 503, json: {} })
    }
    const json = path === '/api/config' ? { community: true, defaultProvider: provider.id, providers: [provider] }
      : path === '/api/s2st-health' ? { available: true } : {}
    return route.fulfill({ json })
  })
  await page.goto(url)
  if (conversation) await page.getByRole('button', { name: 'Conversation', exact: true }).click()
  const audio = page.locator('.community-audio-input')
  const choose = (name, buffer) => audio.locator('input[type=file]').setInputFiles({ name, mimeType: 'audio/wav', buffer })
  const start = page.locator('.canary-quick-start')
  const notice = page.locator('.realtime-showcase-notices')
  const consent = page.locator('.ai-consent-dialog .is-primary')

  async function expectBlocked(name) {
    await start.click()
    await expect(notice).toContainText(name)
    await expect(consent).toBeHidden()
    expect(attempts).toBe(0)
  }

  await choose('broken.wav', invalid)
  await expect(audio.getByRole('alert')).toContainText('broken.wav')
  await expectBlocked('broken.wav')
  await choose('rehearsal.wav', valid)
  await expect(audio.getByRole('status')).toContainText(/Selected rehearsal\.wav|已选择 rehearsal\.wav/)
  await expect(notice.filter({ hasText: 'broken.wav' })).toHaveCount(0)

  await choose('broken.wav', invalid)
  await expect(audio.getByRole('alert')).toBeVisible()
  await expect(notice.filter({ hasText: 'broken.wav' })).toHaveCount(0)
  await expectBlocked('broken.wav')
  await audio.locator('select').selectOption('microphone')
  await expect(notice.filter({ hasText: 'broken.wav' })).toHaveCount(0)

  await choose('slow.wav', invalid)
  await expect(audio.getByRole('status')).toContainText('slow.wav')
  await expectBlocked('slow.wav')
  await choose('current.wav', valid)
  await expect(audio.getByRole('status')).toContainText('current.wav')
  await page.evaluate(() => window.finishRead())
  await expect(notice.filter({ hasText: 'slow.wav' })).toHaveCount(0)
  await expect(audio.getByRole('status')).toContainText(/Selected current\.wav|已选择 current\.wav/)

  // A session failure must survive subsequent source changes.
  await start.click()
  const request = page.waitForResponse(response => response.url().endsWith('/ws/session'))
  await consent.click()
  expect((await request).status()).toBe(503)
  await expect(notice).toBeVisible()
  expect(attempts).toBe(1)
  const failure = await notice.innerText()
  expect(failure.trim()).not.toBe('')
  await choose('another.wav', invalid)
  await expect(audio.getByRole('alert')).toBeVisible()
  if (conversation) await start.click()
  await choose('replacement.wav', valid)
  await expect(audio.getByRole('status')).toContainText(/Selected replacement\.wav|已选择 replacement\.wav/)
  await expect(notice).toHaveText(failure)
  expect(attempts).toBe(1)
  await page.close()
}

const server = await preview({ root: 'web', preview: { host: '127.0.0.1', port: 0 } })
try {
  const browser = await chromium.launch({
    executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE,
    args: ['--use-fake-device-for-media-stream', '--use-fake-ui-for-media-stream'],
  })
  try {
    for (const conversation of [false, true]) {
      console.log(conversation ? 'Conversation' : 'Solo')
      await checkRecovery(browser, server.resolvedUrls.local[0], conversation)
    }
  } finally {
    await browser.close()
  }
} finally {
  await server.close()
}
