import { renderToStaticMarkup } from 'react-dom/server'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { AppLanguageProvider } from '../lib/AppLanguageProvider'
import type { AppLanguage } from '../lib/i18n'
import { QUICK_AUDIO_KEY } from '../lib/quickAudio'
import MultilingualShowcasePage, { PlaybackVolumeRow } from './MultilingualShowcasePage'

const sessions = vi.hoisted(() => [] as Array<{ playbackVolume?: number; backfill?: unknown }>)
vi.mock('@simultrans/ui-shared/src/hooks/useMultilingualRealtimeSession', async (importOriginal) => {
  const original = await importOriginal<typeof import('@simultrans/ui-shared/src/hooks/useMultilingualRealtimeSession')>()
  return {
    ...original,
    useMultilingualRealtimeSession: (options: Parameters<typeof original.useMultilingualRealtimeSession>[0]) => {
      sessions.push(options)
      return original.useMultilingualRealtimeSession(options)
    },
  }
})

const row = (language: AppLanguage, volume = 40) => renderToStaticMarkup(
  <AppLanguageProvider initialLanguage={language}><PlaybackVolumeRow volume={volume} onChange={vi.fn()} /></AppLanguageProvider>,
)

describe('playback volume of the translated speech', () => {
  let saved: string | null
  beforeEach(() => {
    saved = null
    sessions.length = 0
    vi.stubGlobal('localStorage', { getItem: (key: string) => (key === QUICK_AUDIO_KEY ? saved : null), setItem: vi.fn(), removeItem: vi.fn() })
    vi.stubGlobal('window', { location: { search: '', pathname: '/', hostname: 'localhost', href: 'http://localhost/' }, addEventListener: vi.fn(), removeEventListener: vi.fn(), matchMedia: () => ({ matches: false }) })
  })
  afterEach(() => { vi.unstubAllGlobals() })

  it.each([
    ['full volume when nothing is saved', null, 1],
    ['the saved volume', '{"volume":40}', 0.4],
    ['silence at 0%', '{"volume":0}', 0],
  ])('starts a solo session with %s', (_, value, expected) => {
    saved = value
    renderToStaticMarkup(<AppLanguageProvider initialLanguage="en"><MultilingualShowcasePage /></AppLanguageProvider>)
    expect(sessions[0].playbackVolume).toBe(expected)
  })

  it('shows a labelled slider with the current percentage', () => {
    const html = row('en')
    expect(html).toMatch(/<input[^>]*aria-label="Playback volume"[^>]*type="range"[^>]*value="40"/)
    expect(html).toContain('40%')
  })

  it.each<AppLanguage>(['en', 'de', 'id', 'tr'])('has no Chinese in %s', (language) => {
    expect(row(language)).not.toMatch(/\p{Script=Han}/u)
  })
})
