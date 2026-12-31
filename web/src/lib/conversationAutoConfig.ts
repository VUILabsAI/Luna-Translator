import {
  buildConversationAutoStartConfig,
  isConversationAutoPairSupported,
  parseConversationAutoCapability,
  type ConversationAutoCapability,
  type ConversationAutoSide,
  type ConversationAutoStartConfig,
  type UtteranceSideVerdict,
} from '@simultrans/core/conversationAuto'
import type { MultilingualShowcaseRow } from './multilingualShowcase'
import { conversationHistoryRowId } from './conversationAudio'

export const WEB_CONVERSATION_AUTO_PREF_KEY = 'luna.conversation.autoRecognize.v1'

export function readWebConversationAutoPreference(): boolean {
  try {
    const raw = globalThis.localStorage?.getItem(WEB_CONVERSATION_AUTO_PREF_KEY)
    return raw === null || raw === undefined ? true : raw === '1'
  } catch {
    return true
  }
}

export function saveWebConversationAutoPreference(enabled: boolean): void {
  try {
    globalThis.localStorage?.setItem(WEB_CONVERSATION_AUTO_PREF_KEY, enabled ? '1' : '0')
  } catch {
    // Storage unavailable.
  }
}

export function resolveWebConversationAutoConfig(input: {
  configPayload: unknown
  providerId?: string
  topLanguage: string
  bottomLanguage: string
  dualMicEnabled?: boolean
  primarySide?: ConversationAutoSide
  userTurnMode?: 'auto' | 'manual'
  lockedSide?: ConversationAutoSide
}): { capability: ConversationAutoCapability | null; startConfig: ConversationAutoStartConfig | null } {
  const capability = parseConversationAutoCapability(
    input.configPayload && typeof input.configPayload === 'object'
      ? (input.configPayload as Record<string, unknown>).conversationAuto
      : null,
  )
  if (!capability || input.dualMicEnabled || (input.userTurnMode === 'manual' && !input.lockedSide)) {
    return { capability, startConfig: null }
  }
  if (!isConversationAutoPairSupported(capability, input.topLanguage, input.bottomLanguage, input.providerId)) {
    return { capability, startConfig: null }
  }
  return {
    capability,
    startConfig: buildConversationAutoStartConfig({
      top: input.topLanguage,
      bottom: input.bottomLanguage,
      turnMode: input.lockedSide ? 'manual' : 'auto',
      ...(input.lockedSide ? { lockedSide: input.lockedSide } : {}),
      primarySide: input.primarySide ?? 'bottom',
      speakerphonePolicy: capability.speakerphonePolicy,
    }),
  }
}

export type WebConversationAutoTurn = {
  sessionId: string
  side: ConversationAutoSide
  sourceLanguage: string
  targetLanguage: string
  rows: MultilingualShowcaseRow[]
}

/**
 * Attribute single-WS automatic conversation rows into per-side turns
 * and unified language-tagged rows for HomeConversation split panels & history.
 */
export function buildWebConversationAutoTurns(input: {
  sessionId: string
  rawRows: readonly MultilingualShowcaseRow[]
  verdicts: Readonly<Record<string, UtteranceSideVerdict>>
  topLanguage: string
  bottomLanguage: string
  turnMode?: 'auto' | 'manual'
  fallbackSide?: ConversationAutoSide
  rememberedSides?: Map<string, ConversationAutoSide>
}): {
  turns: WebConversationAutoTurn[]
  unifiedRows: MultilingualShowcaseRow[]
} {
  const { sessionId, rawRows, verdicts, topLanguage, bottomLanguage, turnMode = 'auto', fallbackSide = 'bottom', rememberedSides } = input
  const turns: WebConversationAutoTurn[] = []
  const unifiedRows: MultilingualShowcaseRow[] = []

  const appendTurnRow = (side: ConversationAutoSide, sourceLanguage: string, targetLanguage: string, row: MultilingualShowcaseRow) => {
    const last = turns[turns.length - 1]
    if (last && last.side === side && last.sourceLanguage === sourceLanguage && last.targetLanguage === targetLanguage) {
      last.rows.push(row)
      return
    }
    turns.push({ sessionId, side, sourceLanguage, targetLanguage, rows: [row] })
  }

  for (const raw of rawRows) {
    const verdict = verdicts[raw.id]
    const rowId = conversationHistoryRowId(sessionId, raw.id)
    if (verdict?.side === 'other') {
      rememberedSides?.delete(rowId)
      const sourceLang = verdict.sourceLanguage && verdict.sourceLanguage !== 'unknown' ? verdict.sourceLanguage : 'auto'
      const otherRow: MultilingualShowcaseRow = {
        ...raw,
        id: rowId,
        sourceLanguage: sourceLang,
      }
      unifiedRows.push(otherRow)
      appendTurnRow('top', sourceLang, topLanguage, { ...otherRow, id: `${rowId}:top` })
      appendTurnRow('bottom', sourceLang, bottomLanguage, { ...otherRow, id: `${rowId}:bottom` })
      continue
    }

    let attributedSide: ConversationAutoSide | null = null
    if (verdict?.side === 'top' || verdict?.side === 'bottom') {
      attributedSide = verdict.side
      rememberedSides?.set(rowId, verdict.side)
    } else {
      const remembered = rememberedSides?.get(rowId)
      if (remembered) {
        attributedSide = remembered
      } else if (turnMode === 'manual') {
        attributedSide = fallbackSide
        rememberedSides?.set(rowId, attributedSide)
      }
    }
    if (!attributedSide) {
      const undecidedRow: MultilingualShowcaseRow = {
        ...raw,
        id: rowId,
        sourceLanguage: 'unknown',
      }
      unifiedRows.push(undecidedRow)
      appendTurnRow('top', 'unknown', topLanguage, { ...undecidedRow, id: `${rowId}:top` })
      appendTurnRow('bottom', 'unknown', bottomLanguage, { ...undecidedRow, id: `${rowId}:bottom` })
      continue
    }
    const sourceLang = attributedSide === 'top' ? topLanguage : bottomLanguage
    const targetLang = attributedSide === 'top' ? bottomLanguage : topLanguage
    const attributedRow: MultilingualShowcaseRow = {
      ...raw,
      id: rowId,
      sourceLanguage: sourceLang,
      translations: { ...raw.translations, [sourceLang]: raw.source },
    }
    unifiedRows.push(attributedRow)
    appendTurnRow(attributedSide, sourceLang, targetLang, attributedRow)
  }

  return { turns, unifiedRows }
}

/**
 * Deduplicate `:top` / `:bottom` copies emitted for `'other'` or undecided rows before
 * persisting consumer history or checkpoints, preserving both translations on one row.
 */
export function deduplicateConversationHistoryRows(rows: readonly MultilingualShowcaseRow[]): MultilingualShowcaseRow[] {
  const byId = new Map<string, MultilingualShowcaseRow>()
  for (const row of rows) {
    const baseId = row.id.endsWith(':top')
      ? row.id.slice(0, -4)
      : row.id.endsWith(':bottom')
        ? row.id.slice(0, -7)
        : row.id
    const existing = byId.get(baseId)
    if (!existing) {
      byId.set(baseId, baseId === row.id ? row : { ...row, id: baseId })
      continue
    }
    const existingLang = existing.sourceLanguage
    const rowLang = row.sourceLanguage
    const mergedLang = existingLang && existingLang !== 'unknown'
      ? existingLang
      : (rowLang && rowLang !== 'unknown' ? rowLang : (existingLang || rowLang))
    byId.set(baseId, {
      ...existing,
      source: existing.source || row.source,
      sourceLanguage: mergedLang,
      translations: { ...existing.translations, ...row.translations },
      outputAudioStarts: { ...existing.outputAudioStarts, ...row.outputAudioStarts },
      outputAudioEnds: { ...existing.outputAudioEnds, ...row.outputAudioEnds },
    })
  }
  return [...byId.values()]
}
