import { renderToStaticMarkup } from 'react-dom/server'
import { describe, expect, it } from 'vitest'
import { ConversationTranscript } from '../components/HomeConversation'
import LocalizedText from '../components/LocalizedText'
import { AppLanguageProvider } from './AppLanguageProvider'
import { translateUiLabel, type AppLanguage } from './i18n'

describe('React app localization', () => {
  it('preserves Indonesian placeholders and unknown text', () => {
    expect(translateUiLabel('历史记录', 'id')).toBe('Riwayat')
    expect(translateUiLabel('unlisted label', 'id')).toBe('unlisted label')
    expect(translateUiLabel('{count} 处匹配', 'id')).toBe('{count} hasil')
  })

  it('preserves Turkish placeholders, fragments and unknown text', () => {
    expect(translateUiLabel('历史记录', 'tr')).toBe('Geçmiş')
    expect(translateUiLabel('unlisted label', 'tr')).toBe('unlisted label')
    expect(translateUiLabel('{count} 处匹配', 'tr')).toBe('{count} eşleşme')
    expect(translateUiLabel('最多选择 {count} 种输出语言', 'tr')).toContain('{count}')
    expect(translateUiLabel('等待', 'tr') + 'Türkçe' + translateUiLabel('译文…', 'tr')).toBe('Çeviri bekleniyor: Türkçe…')
  })

  it('switches UI labels without changing transcript or history content', () => {
    const transcript = '历史记录 / 译文 / Start interpreting'
    const history = '历史记录 / 译文 / Start interpreting'
    const row = {
      id: 'preserved-row',
      source: transcript,
      sourceLanguage: 'zh',
      startMs: 0,
      committed: true,
      translations: { zh: transcript, en: history },
      outputAudioStarts: {},
      outputAudioEnds: {},
    }
    const labels: Array<[AppLanguage, string]> = [
      ['zh-CN', '历史记录'],
      ['en', 'History'],
      ['de', 'Verlauf'],
      ['id', 'Riwayat'],
      ['tr', 'Geçmiş'],
    ]

    for (const [language, expectedLabel] of labels) {
      const markup = renderToStaticMarkup(
        <AppLanguageProvider initialLanguage={language}>
          <main>
            <button type="button"><LocalizedText source="历史记录" /></button>
            <ConversationTranscript
              languages={['zh', 'en']}
              rowsByLanguage={{ zh: [row], en: [row] }}
              activeSide="top"
              onActiveSideChange={() => {}}
            />
            <p className="live-transcript">{transcript}</p>
            <p className="conversation-history">{history}</p>
          </main>
        </AppLanguageProvider>,
      )

      expect(markup).toContain(`<button type="button">${expectedLabel}</button>`)
      expect(markup).toContain(`<p class="live-transcript">${transcript}</p>`)
      expect(markup).toContain(`<p class="conversation-history">${history}</p>`)
      expect(markup).toContain(transcript)
      expect(markup).toContain(history)
    }
  })
})
