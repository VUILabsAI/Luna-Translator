import { createElement } from 'react'
import { renderToStaticMarkup } from 'react-dom/server'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { AIConsentHost } from '../components/AIConsentHost'
import { AppLanguageProvider } from './AppLanguageProvider'
import type { AppLanguage } from './i18n'
import { aiConsentStorageKey, hasAIConsent } from './aiConsent'

const dialogText = (initialLanguage: AppLanguage, local = false) =>
  renderToStaticMarkup(createElement(AppLanguageProvider, { initialLanguage, children: createElement(AIConsentHost, { local }) }))

describe('AI consent disclosure', () => {
  beforeEach(() => {
    const values = new Map<string, string>()
    vi.stubGlobal('localStorage', {
      getItem: (key: string) => values.get(key) ?? null,
      setItem: (key: string, value: string) => void values.set(key, value),
      removeItem: (key: string) => void values.delete(key),
    })
  })

  it('asks again when consent was saved under the text that did not disclose voice replication', () => {
    localStorage.setItem(aiConsentStorageKey(), JSON.stringify({ version: '2026-09-21', timestamp: 1 }))
    expect(hasAIConsent()).toBe(false)
  })

  it.each(['zh-CN', 'en', 'de', 'id', 'tr'] as const)('describes only local processing in %s', (language) => {
    const text = dialogText(language, true)
    expect(text).toContain(language === 'zh-CN' ? '局域网' : 'LAN')
    expect(text).not.toMatch(/Gemini|OpenAI|百炼/)
  })

  it('names every processor and discloses Gemini voice replication', () => {
    const text = dialogText('zh-CN')
    for (const processor of ['Luna', '阿里云百炼', 'OpenAI', 'Google Gemini']) expect(text).toContain(processor)
    expect(text).toContain('译音将复刻您的声音')
  })

  it.each(['en', 'de', 'id', 'tr'] as const)('discloses the same in %s, without Chinese text', (language) => {
    const text = dialogText(language)
    expect(text).not.toMatch(/\p{Script=Han}|[{}]/u)
    for (const processor of ['Luna', 'Alibaba Cloud Model Studio', 'OpenAI', 'Google Gemini']) expect(text).toContain(processor)
    expect(text).toContain('href="/legal/privacy-policy"')
  })
})
