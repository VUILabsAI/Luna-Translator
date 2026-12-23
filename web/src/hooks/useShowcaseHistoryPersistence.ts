import { useCallback, useEffect, useRef, useState } from 'react'
import type { Status } from '@simultrans/ui-shared/src/hooks/useSessionRuntime'
import {
  clearConsumerHistoryCheckpoint,
  saveConsumerHistory,
  type ConsumerHistoryInput,
} from '../lib/consumerHistory'

const terminalStatus = (status: Status) => status === 'finished' || status === 'error'

export interface UseShowcaseHistoryPersistenceOptions {
  initialHistoryId?: string
  status: Status
  sessionId: string
  audioSessionIds: string[]
  canSave: boolean
  buildInput: () => ConsumerHistoryInput
  waitForAudioSave: (sessionId: string) => Promise<unknown>
  saveHistory?: typeof saveConsumerHistory
  clearCheckpoint?: typeof clearConsumerHistoryCheckpoint
}

export function useShowcaseHistoryPersistence({
  initialHistoryId = '',
  status,
  sessionId,
  audioSessionIds,
  canSave,
  buildInput,
  waitForAudioSave,
  saveHistory = saveConsumerHistory,
  clearCheckpoint = clearConsumerHistoryCheckpoint,
}: UseShowcaseHistoryPersistenceOptions) {
  const [snapshotError, setSnapshotError] = useState('')
  const [savedHistoryId, setSavedHistoryId] = useState(initialHistoryId)
  const [historySaving, setHistorySaving] = useState(false)
  const [completionRequested, setCompletionRequested] = useState(false)
  const finalizedSessionIdRef = useRef('')
  const snapshotSavingRef = useRef(false)
  const sessionGenerationRef = useRef(0)
  const latestRef = useRef({
    audioSessionIds,
    buildInput,
    waitForAudioSave,
    saveHistory,
    clearCheckpoint,
  })
  latestRef.current = {
    audioSessionIds,
    buildInput,
    waitForAudioSave,
    saveHistory,
    clearCheckpoint,
  }

  useEffect(() => () => {
    sessionGenerationRef.current += 1
  }, [])

  useEffect(() => {
    if (status === 'idle') {
      if (completionRequested) setCompletionRequested(false)
      return
    }
    if (!terminalStatus(status)) return
    const autoFinalize = Boolean(sessionId) && finalizedSessionIdRef.current !== sessionId
    if (!completionRequested && !autoFinalize) return
    if (sessionId) finalizedSessionIdRef.current = sessionId
    if (completionRequested) setCompletionRequested(false)
    if (!canSave || snapshotSavingRef.current) return
    const saveGeneration = sessionGenerationRef.current
    snapshotSavingRef.current = true
    setHistorySaving(true)
    const {
      audioSessionIds: localAudioSessionIds,
      buildInput: buildSnapshotInput,
      waitForAudioSave: waitAudio,
      saveHistory: persistHistory,
      clearCheckpoint: clearLocalCheckpoint,
    } = latestRef.current
    const localSessionId = sessionId
    const input = buildSnapshotInput()
    void persistHistory(input).then((saved) => {
      clearLocalCheckpoint(localSessionId)
      void Promise.all(localAudioSessionIds.map((id) => waitAudio(id))).catch(() => undefined)
      if (sessionGenerationRef.current !== saveGeneration) return
      snapshotSavingRef.current = false
      setHistorySaving(false)
      setSavedHistoryId(saved.id)
    }).catch((caught) => {
      if (sessionGenerationRef.current !== saveGeneration) return
      snapshotSavingRef.current = false
      setHistorySaving(false)
      setSnapshotError(caught instanceof Error ? caught.message : '无法保存同传历史记录。')
    })
  }, [canSave, completionRequested, sessionId, status])

  const requestCompletion = useCallback(() => {
    setCompletionRequested(true)
  }, [])

  const resetForNewSession = useCallback(() => {
    sessionGenerationRef.current += 1
    snapshotSavingRef.current = false
    setSnapshotError('')
    setSavedHistoryId('')
    setHistorySaving(false)
    setCompletionRequested(false)
  }, [])

  return {
    snapshotError,
    setSnapshotError,
    savedHistoryId,
    setSavedHistoryId,
    historySaving,
    completionRequested,
    requestCompletion,
    resetForNewSession,
  }
}
