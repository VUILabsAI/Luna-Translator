import { afterEach, describe, expect, it, vi } from 'vitest'
import {
  buildWebConversationAutoTurns,
  deduplicateConversationHistoryRows,
  readWebConversationAutoPreference,
  resolveWebConversationAutoConfig,
  saveWebConversationAutoPreference,
  WEB_CONVERSATION_AUTO_PREF_KEY,
} from './conversationAutoConfig'

afterEach(() => {
  vi.unstubAllGlobals()
})

describe('conversationAutoConfig', () => {
  it('defaults preference to true and persists explicit toggles', () => {
    const store = new Map<string, string>()
    vi.stubGlobal('localStorage', {
      getItem: (key: string) => store.get(key) ?? null,
      setItem: (key: string, value: string) => { store.set(key, value) },
    })
    expect(readWebConversationAutoPreference()).toBe(true)
    saveWebConversationAutoPreference(false)
    expect(store.get(WEB_CONVERSATION_AUTO_PREF_KEY)).toBe('0')
    expect(readWebConversationAutoPreference()).toBe(false)
    saveWebConversationAutoPreference(true)
    expect(readWebConversationAutoPreference()).toBe(true)
  })

  it('resolves start config only for supported providers, pairs and single mic', () => {
    const payload = {
      conversationAuto: {
        version: 1,
        enabled: true,
        supportedProviders: ['demo', 'luna'],
        supportedLanguages: ['zh', 'en'],
        excludedPairs: [],
        speakerphonePolicy: 'turn_end_play',
      },
    }
    expect(resolveWebConversationAutoConfig({
      configPayload: payload, providerId: 'luna', topLanguage: 'en', bottomLanguage: 'zh',
    }).startConfig).toMatchObject({ version: 1, top: 'en', bottom: 'zh', turnMode: 'auto' })
    expect(resolveWebConversationAutoConfig({
      configPayload: payload, providerId: 'openai', topLanguage: 'en', bottomLanguage: 'zh',
    }).startConfig).toBeNull()
    expect(resolveWebConversationAutoConfig({
      configPayload: payload, providerId: 'luna', topLanguage: 'en', bottomLanguage: 'zh', dualMicEnabled: true,
    }).startConfig).toBeNull()
  })

  it('attributes verdicts, keeps undecided rows symmetric and deduplicates history rows', () => {
    const rawRows = [
      { id: 'bvad-1', source: '你好', startMs: 0, committed: true, translations: { en: 'Hello' }, outputAudioStarts: {}, outputAudioEnds: {} },
      { id: 'bvad-2', source: 'Hi', startMs: 1200, committed: true, translations: { zh: '嗨' }, outputAudioStarts: {}, outputAudioEnds: {} },
      { id: 'bvad-3', source: '...', startMs: 2200, committed: false, translations: {}, outputAudioStarts: {}, outputAudioEnds: {} },
    ]
    const built = buildWebConversationAutoTurns({
      sessionId: 'cs-1',
      rawRows,
      verdicts: {
        'bvad-1': { utteranceId: 'bvad-1', side: 'bottom', sourceLanguage: 'zh', method: 'audio', confidence: 1, revision: 1, final: true, speechLanguage: '' },
        'bvad-2': { utteranceId: 'bvad-2', side: 'top', sourceLanguage: 'en', method: 'audio', confidence: 1, revision: 1, final: true, speechLanguage: '' },
      },
      topLanguage: 'en',
      bottomLanguage: 'zh',
    })
    expect(built.unifiedRows[0].sourceLanguage).toBe('zh')
    expect(built.unifiedRows[1].sourceLanguage).toBe('en')
    expect(built.unifiedRows[2].sourceLanguage).toBe('unknown')

    const deduped = deduplicateConversationHistoryRows(built.turns.flatMap(turn => turn.rows))
    expect(deduped).toHaveLength(3)
    expect(deduped.map(row => row.id)).toEqual([
      'conversation-turn/cs-1/bvad-1',
      'conversation-turn/cs-1/bvad-2',
      'conversation-turn/cs-1/bvad-3',
    ])
  })
})
