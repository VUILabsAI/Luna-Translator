import { describe, expect, it } from 'vitest'
import {
  buildConversationAutoStartConfig,
  buildSetConversationTurnMessage,
  isConversationAutoPairSupported,
  parseConversationAutoCapability,
  parseConversationAutoState,
  parseUtteranceSideEvent,
} from '@simultrans/core/conversationAuto'

describe('conversationAuto contract', () => {
  it('parses capability including supportedProviders and supportedLanguages', () => {
    const cap = parseConversationAutoCapability({
      version: 1,
      enabled: true,
      supportedProviders: ['demo', 'luna'],
      supportedLanguages: ['zh', 'en'],
      excludedPairs: [['zh', 'yue']],
      speakerphonePolicy: 'turn_end_play',
    })
    expect(cap).toEqual({
      version: 1,
      enabled: true,
      supportedProviders: ['demo', 'luna'],
      supportedLanguages: ['zh', 'en'],
      excludedPairs: [['zh', 'yue']],
      speakerphonePolicy: 'turn_end_play',
    })
    expect(isConversationAutoPairSupported(cap, 'zh', 'en', 'luna')).toBe(true)
    expect(isConversationAutoPairSupported(cap, 'en', 'zh', 'demo')).toBe(true)
    expect(isConversationAutoPairSupported(cap, 'zh', 'en', 'openai')).toBe(false)
    expect(isConversationAutoPairSupported(cap, 'zh', 'de', 'luna')).toBe(false)
    expect(isConversationAutoPairSupported(cap, 'zh', 'zh', 'luna')).toBe(false)
  })

  it('rejects disabled or mismatched capability version', () => {
    expect(parseConversationAutoCapability({ version: 1, enabled: false })).toBeNull()
    expect(parseConversationAutoCapability({ version: 2, enabled: true })).toBeNull()
  })

  it('parses state, utterance_side events and builds control messages', () => {
    expect(parseConversationAutoState({
      version: 1, top: 'en', bottom: 'zh', turnMode: 'manual', lockedSide: 'top', primarySide: 'bottom', revision: 3,
    })).toEqual({
      version: 1, top: 'en', bottom: 'zh', turnMode: 'manual', lockedSide: 'top', primarySide: 'bottom', speakerphonePolicy: 'turn_end_play', revision: 3,
    })
    expect(parseUtteranceSideEvent({
      type: 'utterance_side', utteranceId: 'bvad-1', side: 'bottom', sourceLanguage: 'zh', method: 'audio', confidence: 1, revision: 1, final: true,
    })?.side).toBe('bottom')
    expect(buildConversationAutoStartConfig({ top: 'EN', bottom: 'ZH', turnMode: 'auto', primarySide: 'bottom' })).toEqual({
      version: 1, top: 'en', bottom: 'zh', turnMode: 'auto', primarySide: 'bottom', speakerphonePolicy: 'turn_end_play',
    })
    expect(buildSetConversationTurnMessage({ mode: 'manual', side: 'top', revision: 2, requestId: 'r1' })).toEqual({
      type: 'set_conversation_turn', mode: 'manual', side: 'top', revision: 2, requestId: 'r1',
    })
  })
})
