// Conversation auto-switch protocol contract shared by Web and community backend.
export const CONVERSATION_AUTO_VERSION = 1

export type ConversationAutoTurnMode = 'auto' | 'manual'
export type ConversationAutoSide = 'top' | 'bottom'
export type ConversationAutoVerdictSide = ConversationAutoSide | 'other' | 'unknown'
export type ConversationAutoSpeakerphonePolicy = 'turn_end_play' | 'immediate'
export type UtteranceLanguageMethod = 'manual' | 'similarity' | 'script' | 'text' | 'audio' | 'fallback' | 'unknown'

export type ConversationAutoCapability = {
  version: number
  enabled: boolean
  excludedPairs: ReadonlyArray<readonly [string, string]>
  supportedProviders?: ReadonlyArray<string>
  supportedLanguages?: ReadonlyArray<string>
  speakerphonePolicy: ConversationAutoSpeakerphonePolicy
}

export type ConversationAutoStartConfig = {
  version: typeof CONVERSATION_AUTO_VERSION
  top: string
  bottom: string
  turnMode: ConversationAutoTurnMode
  lockedSide?: ConversationAutoSide | null
  primarySide: ConversationAutoSide
  speakerphonePolicy: ConversationAutoSpeakerphonePolicy
}

export type ConversationAutoState = {
  version: number
  top: string
  bottom: string
  turnMode: ConversationAutoTurnMode
  lockedSide: ConversationAutoSide | null
  primarySide: ConversationAutoSide
  speakerphonePolicy: ConversationAutoSpeakerphonePolicy
  revision: number
}

export type UtteranceSideVerdict = {
  utteranceId: string
  side: ConversationAutoVerdictSide
  sourceLanguage: string
  method: UtteranceLanguageMethod
  confidence: number
  revision: number
  final: boolean
  speechLanguage: string
}

const VALID_METHODS = new Set<UtteranceLanguageMethod>([
  'manual', 'similarity', 'script', 'text', 'audio', 'fallback', 'unknown',
])

const VALID_VERDICT_SIDES = new Set<ConversationAutoVerdictSide>([
  'top', 'bottom', 'other', 'unknown',
])

function baseLang(code: string | undefined | null): string {
  const norm = (code || '').trim().toLowerCase().replace(/_/g, '-')
  if (!norm) return ''
  const idx = norm.indexOf('-')
  return idx > 0 ? norm.slice(0, idx) : norm
}

export function parseConversationAutoCapability(raw: unknown): ConversationAutoCapability | null {
  if (!raw || typeof raw !== 'object') return null
  const obj = raw as Record<string, unknown>
  if (obj.enabled !== true || Number(obj.version) !== CONVERSATION_AUTO_VERSION) return null
  const excludedPairs: [string, string][] = []
  if (Array.isArray(obj.excludedPairs)) {
    for (const pair of obj.excludedPairs) {
      if (Array.isArray(pair) && pair.length === 2 && typeof pair[0] === 'string' && typeof pair[1] === 'string') {
        const a = baseLang(pair[0])
        const b = baseLang(pair[1])
        if (a && b && a !== b) excludedPairs.push([a, b])
      }
    }
  }
  const supportedProviders = Array.isArray(obj.supportedProviders)
    ? obj.supportedProviders.filter((item): item is string => typeof item === 'string' && item.trim() !== '').map((item) => item.trim())
    : undefined
  const supportedLanguages = Array.isArray(obj.supportedLanguages)
    ? obj.supportedLanguages.filter((item): item is string => typeof item === 'string' && item.trim() !== '').map((item) => baseLang(item))
    : undefined
  const speakerphonePolicy: ConversationAutoSpeakerphonePolicy =
    obj.speakerphonePolicy === 'immediate' ? 'immediate' : 'turn_end_play'
  return {
    version: CONVERSATION_AUTO_VERSION,
    enabled: true,
    excludedPairs,
    ...(supportedProviders && supportedProviders.length > 0 ? { supportedProviders } : {}),
    ...(supportedLanguages && supportedLanguages.length > 0 ? { supportedLanguages } : {}),
    speakerphonePolicy,
  }
}

export function isConversationAutoPairSupported(
  capability: ConversationAutoCapability | null | undefined,
  top: string,
  bottom: string,
  providerId?: string,
): boolean {
  if (!capability?.enabled) return false
  if (capability.supportedProviders && capability.supportedProviders.length > 0 && providerId && !capability.supportedProviders.includes(providerId)) {
    return false
  }
  const a = baseLang(top)
  const b = baseLang(bottom)
  if (!a || !b || a === b) return false
  if (capability.supportedLanguages && capability.supportedLanguages.length > 0) {
    if (!capability.supportedLanguages.includes(a) || !capability.supportedLanguages.includes(b)) {
      return false
    }
  }
  return !capability.excludedPairs.some(([x, y]) => (a === x && b === y) || (a === y && b === x))
}

export function parseConversationAutoState(raw: unknown): ConversationAutoState | null {
  if (!raw || typeof raw !== 'object') return null
  const obj = raw as Record<string, unknown>
  if (Number(obj.version) !== CONVERSATION_AUTO_VERSION) return null
  const top = baseLang(typeof obj.top === 'string' ? obj.top : '')
  const bottom = baseLang(typeof obj.bottom === 'string' ? obj.bottom : '')
  const turnMode: ConversationAutoTurnMode = obj.turnMode === 'manual' ? 'manual' : 'auto'
  const lockedSide: ConversationAutoSide | null =
    obj.lockedSide === 'top' || obj.lockedSide === 'bottom' ? obj.lockedSide : null
  const primarySide: ConversationAutoSide = obj.primarySide === 'top' ? 'top' : 'bottom'
  const speakerphonePolicy: ConversationAutoSpeakerphonePolicy =
    obj.speakerphonePolicy === 'immediate' ? 'immediate' : 'turn_end_play'
  const revision = typeof obj.revision === 'number' && Number.isFinite(obj.revision) ? obj.revision : 0
  return {
    version: CONVERSATION_AUTO_VERSION,
    top,
    bottom,
    turnMode,
    lockedSide,
    primarySide,
    speakerphonePolicy,
    revision,
  }
}

export function parseUtteranceSideEvent(raw: unknown): UtteranceSideVerdict | null {
  if (!raw || typeof raw !== 'object') return null
  const obj = raw as Record<string, unknown>
  if (obj.type !== 'utterance_side') return null
  const utteranceId = typeof obj.utteranceId === 'string' ? obj.utteranceId.trim() : ''
  const side = typeof obj.side === 'string' && VALID_VERDICT_SIDES.has(obj.side as ConversationAutoVerdictSide)
    ? (obj.side as ConversationAutoVerdictSide)
    : null
  if (!utteranceId || !side) return null
  const sourceLanguage = typeof obj.sourceLanguage === 'string' ? obj.sourceLanguage.trim() : 'unknown'
  const method = typeof obj.method === 'string' && VALID_METHODS.has(obj.method as UtteranceLanguageMethod)
    ? (obj.method as UtteranceLanguageMethod)
    : 'unknown'
  const confidence = typeof obj.confidence === 'number' && Number.isFinite(obj.confidence) ? obj.confidence : 0
  const revision = typeof obj.revision === 'number' && Number.isFinite(obj.revision) ? obj.revision : 0
  const final = obj.final === true
  const speechLanguage = typeof obj.speechLanguage === 'string' ? obj.speechLanguage.trim() : ''
  return { utteranceId, side, sourceLanguage, method, confidence, revision, final, speechLanguage }
}

export function buildConversationAutoStartConfig(input: {
  top: string
  bottom: string
  turnMode?: ConversationAutoTurnMode
  lockedSide?: ConversationAutoSide | null
  primarySide?: ConversationAutoSide
  speakerphonePolicy?: ConversationAutoSpeakerphonePolicy
}): ConversationAutoStartConfig {
  const turnMode: ConversationAutoTurnMode = input.turnMode === 'manual' ? 'manual' : 'auto'
  return {
    version: CONVERSATION_AUTO_VERSION,
    top: baseLang(input.top),
    bottom: baseLang(input.bottom),
    turnMode,
    ...(turnMode === 'manual' && (input.lockedSide === 'top' || input.lockedSide === 'bottom')
      ? { lockedSide: input.lockedSide }
      : {}),
    primarySide: input.primarySide === 'top' ? 'top' : 'bottom',
    speakerphonePolicy: input.speakerphonePolicy === 'immediate' ? 'immediate' : 'turn_end_play',
  }
}

export function buildSetConversationTurnMessage(input: {
  mode: ConversationAutoTurnMode
  side?: ConversationAutoSide
  revision: number
  requestId?: string
}): Record<string, unknown> {
  return {
    type: 'set_conversation_turn',
    mode: input.mode,
    ...(input.mode === 'manual' && input.side ? { side: input.side } : {}),
    revision: input.revision,
    ...(input.requestId ? { requestId: input.requestId } : {}),
  }
}
