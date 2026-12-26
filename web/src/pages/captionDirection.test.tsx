import { renderToStaticMarkup } from 'react-dom/server'
import { describe, expect, it } from 'vitest'
import { FinishedSessionView } from '../components/FinishedSessionView'
import { AppLanguageProvider } from '../lib/AppLanguageProvider'
import { buildConsumerHistoryInput } from '../lib/consumerHistory'
import { finishedSessionDataFromRecord } from '../lib/finishedSessionData'
import { communityTargetLanguageOptions } from '../lib/showcasePreferences'
import { SoloTranscriptRow } from './MultilingualShowcasePage'

const noop = () => {}
const feedback = { get: () => undefined, toggle: noop, submitDislike: noop } as Parameters<typeof SoloTranscriptRow>[0]['feedback']

function soloRow(language: string, translation: string, sourcePlayable = false) {
  return renderToStaticMarkup(
    <SoloTranscriptRow
      row={{ id: 'r1', primaryLanguage: language, source: 'يبدأ الاجتماع الساعة 10:30.', startMs: 0, translations: { [language]: translation } }}
      variant="history"
      targetLanguages={[language]}
      primaryLanguage={language}
      terminal
      feedback={feedback}
      showFeedback={false}
      sourcePlayable={sourcePlayable}
      onPrimaryLanguage={noop}
      typewriterEnabled={false}
      onTextProgress={noop}
    />,
  )
}

describe('caption direction', () => {
  it.each([
    ['ar', 'أطلقت شركة OpenAI نموذج GPT-4.'],
    // Starts with a Latin word, so the direction has to come from the language and not from the text.
    ['ar', 'OpenAI أطلقت نموذج GPT-4.'],
    ['ur', 'کمپنی OpenAI نے GPT-4 ماڈل جاری کیا۔'],
  ])('shows %s translations right to left: %s', (language, text) => {
    const html = soloRow(language, text)
    expect(html).toContain(`<strong lang="${language}" dir="rtl">`)
    expect(html).toMatch(/class="showcase-translation-line[^"]* canary-script is-rtl"/)
  })

  it('leaves left-to-right translations unchanged', () => {
    const languages = communityTargetLanguageOptions.map(({ code }) => code).filter(code => code !== 'ar' && code !== 'ur')
    expect(languages).toContain('en')
    for (const language of languages) {
      const html = soloRow(language, 'OpenAI released GPT-4.')
      expect(html).toContain(`<strong lang="${language}">`)
      expect(html).not.toMatch(/canary-script|is-rtl/)
    }
  })

  it.each([false, true])('lets the source line follow its own text (playable: %s)', (sourcePlayable) => {
    const html = soloRow('en', 'The meeting starts at 10:30.', sourcePlayable)
    expect(html).toMatch(new RegExp(`<${sourcePlayable ? 'button' : 'p'}[^>]*class="realtime-showcase-source[^>]*>`))
    expect(html.match(/<[^>]*class="realtime-showcase-source[^>]*>/)?.[0]).toContain('dir="auto"')
  })

  it('applies to both sides of a finished Duo session', () => {
    const row = (side: 'a' | 'b', source: string, language: string, text: string) => ({
      id: side, side, source, startMs: 0, primaryLanguage: language, translations: { [language]: text },
    })
    const input = buildConsumerHistoryInput({
      sessionId: 'left:right', provider: 'gemini', sourceLanguage: 'en', durationMs: 0, targetLanguages: ['ar', 'en'],
      rows: [row('a', 'The meeting starts at 10:30.', 'ar', 'يبدأ الاجتماع الساعة 10:30.'), row('b', 'هل حدّثت التطبيق؟', 'en', 'Did you update the app?')],
    })
    const data = finishedSessionDataFromRecord({ ...input, id: 'h1', createdAt: '2026-12-26T00:00:00Z' })
    const html = renderToStaticMarkup(<AppLanguageProvider initialLanguage="en"><FinishedSessionView data={data} archives={null} readOnly /></AppLanguageProvider>)
    expect(html).toContain('<strong lang="ar" dir="rtl">')
    expect(html).toContain('<strong lang="en">')
    const sources = html.match(/<[^>]*class="realtime-showcase-source[^>]*>/g) ?? []
    expect(sources).toHaveLength(2)
    for (const source of sources) expect(source).toContain('dir="auto"')
  })
})
