// 从仓库根目录执行 node scripts/check-duo-finished.mjs
import { chromium, expect } from '@playwright/test'
import { createServer } from 'vite'

const browser = await chromium.launch({ channel: process.env.PLAYWRIGHT_CHANNEL })
const server = await createServer({ root: 'web', server: { host: '127.0.0.1', port: 0 } })
try {
  await server.listen()
  for (const viewport of [{ width: 1440, height: 900 }, { width: 390, height: 844 }]) {
    const page = await browser.newPage({ baseURL: server.resolvedUrls.local[0], viewport, locale: 'zh-CN' })
    await page.goto('/tests/duo-finished.html')
    const show = (left, right) => page.evaluate(languages => window.showDuo(languages), [left, right])
    const a = page.getByRole('combobox', { name: '选择甲的查看语言' })
    const b = page.getByRole('combobox', { name: '选择乙的查看语言' })
    async function check(left, right, translations) {
      await expect(page.locator('article strong:visible')).toHaveText(translations)
      await expect(a).toHaveAttribute('data-value', left)
      await expect(b).toHaveAttribute('data-value', right)
      await expect(page.getByText(/未保存.*完整译文分段/)).toHaveCount(0)
    }

    await show(['en', 'de'], ['de', 'en'])
    await check('en', 'de', ['Settings', 'Fortsetzen'])
    await a.click()
    await page.getByRole('option').last().click()
    await b.click()
    await page.getByRole('option').last().click()
    await check('de', 'en', ['Einstellungen', 'Resume'])

    await show(['en'], ['de', 'en'])
    await check('en', 'en', ['Settings', 'Resume'])
    await show(['de', 'en'], ['de'])
    await check('en', 'de', ['Settings', 'Fortsetzen'])

    await show([], ['de'])
    await check('', 'de', ['Fortsetzen'])
    await expect(a).toBeDisabled()
    await show([], [])
    await check('', '', [])
    await expect(b).toBeDisabled()
    await show(['de', 'en'], ['en', 'de'])
    await check('de', 'en', ['Einstellungen', 'Resume'])
    await show(['id', 'en'], ['id', 'de'])
    await check('id', 'id', ['Pengaturan', 'Lanjutkan'])
    await page.close()
    console.log(`Duo history language checks passed at ${viewport.width}×${viewport.height}.`)
  }
} finally {
  await browser.close()
  await server.close()
}
