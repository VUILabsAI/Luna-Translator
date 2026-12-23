import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { Status } from '@simultrans/ui-shared/src/hooks/useSessionRuntime'
import {
  buildConsumerHistoryInput,
  saveConsumerHistory,
  type ConsumerFetcher,
  type ConsumerHistoryInput,
} from '../lib/consumerHistory'
import { combineDuoStatus } from '../lib/multilingualShowcase'

type EffectEntry = { deps?: readonly unknown[]; cleanup?: void | (() => void) }

const runtime = {
  cursor: 0,
  states: [] as unknown[],
  refs: [] as { current: unknown }[],
  effects: [] as EffectEntry[],
  pendingEffects: [] as { index: number; create: () => void | (() => void); deps?: readonly unknown[] }[],
  dirty: false,
  mounted: false,
  stateUpdatesAfterUnmount: 0,
  renderCurrent: null as (() => void) | null,
  reset() {
    this.cursor = 0
    this.states = []
    this.refs = []
    this.effects = []
    this.pendingEffects = []
    this.dirty = false
    this.mounted = false
    this.stateUpdatesAfterUnmount = 0
    this.renderCurrent = null
  },
  depsChanged(prev?: readonly unknown[], next?: readonly unknown[]) {
    if (!prev || !next || prev.length !== next.length) return true
    return next.some((value, index) => !Object.is(value, prev[index]))
  },
  flushEffects() {
    for (let guard = 0; this.pendingEffects.length > 0 && guard < 10; guard += 1) {
      const queued = this.pendingEffects.splice(0)
      const toRun = queued.filter((item) => {
        const existing = this.effects[item.index]
        return !existing || this.depsChanged(existing.deps, item.deps)
      })
      for (const item of toRun) {
        const cleanup = this.effects[item.index]?.cleanup
        if (typeof cleanup === 'function') cleanup()
      }
      for (const item of toRun) {
        this.effects[item.index] = { deps: item.deps, cleanup: item.create() }
      }
      if (this.dirty && this.renderCurrent) {
        this.dirty = false
        this.renderCurrent()
      }
    }
  },
  unmount() {
    this.mounted = false
    this.renderCurrent = null
    for (const entry of this.effects) {
      if (typeof entry?.cleanup === 'function') entry.cleanup()
    }
    this.effects = []
  },
}

vi.mock('react', async (importOriginal) => ({
  ...await importOriginal<typeof import('react')>(),
  useState<T>(initial: T | (() => T)) {
    const index = runtime.cursor++
    if (!(index in runtime.states)) {
      runtime.states[index] = typeof initial === 'function' ? (initial as () => T)() : initial
    }
    const setState = (next: T | ((prev: T) => T)) => {
      if (!runtime.mounted) runtime.stateUpdatesAfterUnmount += 1
      const prev = runtime.states[index] as T
      const resolved = typeof next === 'function' ? (next as (p: T) => T)(prev) : next
      if (Object.is(prev, resolved)) return
      runtime.states[index] = resolved
      runtime.dirty = true
      if (runtime.renderCurrent) {
        const render = runtime.renderCurrent
        queueMicrotask(() => {
          if (runtime.dirty && runtime.renderCurrent === render) {
            runtime.dirty = false
            render()
          }
        })
      }
    }
    return [runtime.states[index] as T, setState] as const
  },
  useRef<T>(initial: T) {
    const index = runtime.cursor++
    if (!(index in runtime.refs)) runtime.refs[index] = { current: initial }
    return runtime.refs[index] as { current: T }
  },
  useCallback<T extends (...args: never[]) => unknown>(fn: T) {
    const index = runtime.cursor++
    if (!(index in runtime.refs)) runtime.refs[index] = { current: fn }
    else runtime.refs[index].current = fn
    return runtime.refs[index].current as T
  },
  useEffect(create: () => void | (() => void), deps?: readonly unknown[]) {
    const index = runtime.cursor++
    runtime.pendingEffects.push({ index, create, deps })
  },
}))

import {
  useShowcaseHistoryPersistence,
  type UseShowcaseHistoryPersistenceOptions,
} from './useShowcaseHistoryPersistence'

type Deferred<T> = { promise: Promise<T>; resolve: (value: T) => void; reject: (reason?: unknown) => void }
function deferred<T>(): Deferred<T> {
  let resolve!: (value: T) => void
  let reject!: (reason?: unknown) => void
  const promise = new Promise<T>((res, rej) => { resolve = res; reject = rej })
  return { promise, resolve, reject }
}

const makeInput = (sessionId: string, overrides: Partial<ConsumerHistoryInput> = {}): ConsumerHistoryInput => ({
  sessionId,
  provider: 'luna',
  sourceLanguage: 'en',
  targetLanguage: 'zh',
  durationMs: 1200,
  sourceText: `source for ${sessionId}`,
  translationText: `translation for ${sessionId}`,
  units: [{ id: 'u1', source: `source for ${sessionId}`, text: `translation for ${sessionId}` }],
  ...overrides,
})

const flush = async (turns = 4) => {
  for (let i = 0; i < turns; i += 1) {
    await Promise.resolve()
    runtime.flushEffects()
  }
}

function mountPersistence(overrides: Partial<UseShowcaseHistoryPersistenceOptions> = {}) {
  const clearCheckpoint = vi.fn()
  const waitForAudioSave = vi.fn(async () => undefined)
  const saveHistory = vi.fn(async (input: ConsumerHistoryInput) => ({
    id: `hist-${input.sessionId}`,
    createdAt: '2026-12-23T00:00:00Z',
  }))
  const initialSessionId = overrides.sessionId ?? 'cs-A'
  let props: UseShowcaseHistoryPersistenceOptions = {
    status: 'recording',
    sessionId: initialSessionId,
    audioSessionIds: initialSessionId ? [initialSessionId] : [],
    canSave: true,
    buildInput: () => makeInput(props.sessionId),
    saveHistory,
    clearCheckpoint,
    waitForAudioSave,
    ...overrides,
  }
  let result!: ReturnType<typeof useShowcaseHistoryPersistence>
  runtime.mounted = true
  const render = () => {
    runtime.cursor = 0
    runtime.pendingEffects = []
    result = useShowcaseHistoryPersistence(props)
    runtime.flushEffects()
  }
  runtime.renderCurrent = render
  render()
  return {
    get current() { return result },
    saveHistory,
    clearCheckpoint,
    waitForAudioSave,
    rerender(next: Partial<UseShowcaseHistoryPersistenceOptions>) {
      props = { ...props, ...next }
      render()
    },
    unmount() { runtime.unmount() },
  }
}

describe('useShowcaseHistoryPersistence', () => {
  beforeEach(() => { runtime.reset() })
  afterEach(() => { runtime.unmount(); vi.restoreAllMocks() })

  it('persists history when a Solo session terminates in error with captured captions', async () => {
    const view = mountPersistence({
      sessionId: 'cs-solo-err',
      buildInput: () => makeInput('cs-solo-err', { abnormalExit: true, completionReason: 'client_error' }),
    })

    expect(view.saveHistory).not.toHaveBeenCalled()
    view.rerender({ status: 'error' })
    await flush()

    expect(view.saveHistory).toHaveBeenCalledTimes(1)
    expect(view.saveHistory).toHaveBeenCalledWith(expect.objectContaining({
      sessionId: 'cs-solo-err',
      abnormalExit: true,
      completionReason: 'client_error',
    }))
    expect(view.current.savedHistoryId).toBe('hist-cs-solo-err')
    expect(view.current.historySaving).toBe(false)
    expect(view.clearCheckpoint).toHaveBeenCalledWith('cs-solo-err')
    expect(view.waitForAudioSave).toHaveBeenCalledWith('cs-solo-err')
  })

  it('persists history when a Duo session ends server-side or fails without manual stop', async () => {
    const view = mountPersistence({
      sessionId: 'cs-left-1:cs-right-1',
      audioSessionIds: ['cs-left-1', 'cs-right-1'],
      buildInput: () => makeInput('cs-left-1:cs-right-1', { abnormalExit: false, completionReason: 'client_stopped' }),
    })

    view.rerender({ status: 'finished' })
    await flush()
    expect(view.saveHistory).toHaveBeenCalledTimes(1)
    expect(view.current.savedHistoryId).toBe('hist-cs-left-1:cs-right-1')
    expect(view.waitForAudioSave).toHaveBeenCalledWith('cs-left-1')
    expect(view.waitForAudioSave).toHaveBeenCalledWith('cs-right-1')

    view.current.resetForNewSession()
    view.rerender({
      status: 'recording',
      sessionId: 'cs-left-2:cs-right-2',
      audioSessionIds: ['cs-left-2', 'cs-right-2'],
      buildInput: () => makeInput('cs-left-2:cs-right-2', { abnormalExit: true, completionReason: 'client_error' }),
    })
    view.rerender({ status: 'error' })
    await flush()

    expect(view.saveHistory).toHaveBeenCalledTimes(2)
    expect(view.saveHistory).toHaveBeenLastCalledWith(expect.objectContaining({
      sessionId: 'cs-left-2:cs-right-2',
      abnormalExit: true,
      completionReason: 'client_error',
    }))
    expect(view.current.savedHistoryId).toBe('hist-cs-left-2:cs-right-2')
  })

  it('ignores stale saveConsumerHistory resolution from a prior session and does not block the new session save', async () => {
    const saveA = deferred<{ id: string; createdAt: string }>()
    const saveB = deferred<{ id: string; createdAt: string }>()
    const saveHistory = vi.fn().mockImplementationOnce(() => saveA.promise).mockImplementationOnce(() => saveB.promise)
    const view = mountPersistence({ sessionId: 'cs-A', saveHistory })

    view.rerender({ status: 'finished' })
    await flush()
    expect(view.current.historySaving).toBe(true)

    view.current.resetForNewSession()
    view.rerender({ status: 'recording', sessionId: 'cs-B', audioSessionIds: ['cs-B'], buildInput: () => makeInput('cs-B') })
    await flush()
    expect(view.current.savedHistoryId).toBe('')
    expect(view.current.historySaving).toBe(false)

    view.rerender({ status: 'finished' })
    await flush()
    expect(saveHistory).toHaveBeenCalledTimes(2)
    expect(view.current.historySaving).toBe(true)

    saveB.resolve({ id: 'hist-B', createdAt: '2026-12-23T00:01:00Z' })
    await flush()
    expect(view.current.savedHistoryId).toBe('hist-B')

    saveA.resolve({ id: 'hist-A', createdAt: '2026-12-23T00:00:00Z' })
    await flush()
    expect(view.current.savedHistoryId).toBe('hist-B')
    expect(view.current.historySaving).toBe(false)
    expect(view.clearCheckpoint).toHaveBeenCalledWith('cs-A')
    expect(view.clearCheckpoint).toHaveBeenCalledWith('cs-B')
  })

  it('ignores stale saveConsumerHistory resolution arriving while the new session is still active', async () => {
    const saveA = deferred<{ id: string; createdAt: string }>()
    const view = mountPersistence({ sessionId: 'cs-A', saveHistory: vi.fn().mockImplementationOnce(() => saveA.promise) })

    view.rerender({ status: 'finished' })
    await flush()
    view.current.resetForNewSession()
    view.rerender({ status: 'recording', sessionId: 'cs-B', audioSessionIds: ['cs-B'], buildInput: () => makeInput('cs-B') })
    await flush()

    saveA.resolve({ id: 'hist-A', createdAt: '2026-12-23T00:00:00Z' })
    await flush()
    expect(view.current.savedHistoryId).toBe('')
    expect(view.current.historySaving).toBe(false)
    expect(view.clearCheckpoint).toHaveBeenCalledWith('cs-A')
  })

  it('ignores stale saveConsumerHistory rejection from a prior session', async () => {
    const saveA = deferred<{ id: string; createdAt: string }>()
    const view = mountPersistence({ sessionId: 'cs-A', saveHistory: vi.fn().mockImplementationOnce(() => saveA.promise) })

    view.rerender({ status: 'finished' })
    await flush()
    view.current.resetForNewSession()
    view.rerender({ status: 'recording', sessionId: 'cs-B', audioSessionIds: ['cs-B'], buildInput: () => makeInput('cs-B') })
    await flush()

    saveA.reject(new Error('network timeout'))
    await flush()
    expect(view.current.snapshotError).toBe('')
    expect(view.current.savedHistoryId).toBe('')
    expect(view.current.historySaving).toBe(false)
  })

  it('does not re-save an already finalized session if a subsequent start fails preflight before reset', async () => {
    const view = mountPersistence({ sessionId: 'cs-A' })

    view.rerender({ status: 'finished' })
    await flush()
    expect(view.saveHistory).toHaveBeenCalledTimes(1)

    view.current.resetForNewSession()
    view.rerender({ status: 'connecting', sessionId: 'cs-A' })
    view.rerender({ status: 'error', sessionId: 'cs-A' })
    await flush()
    expect(view.saveHistory).toHaveBeenCalledTimes(1)
  })

  it('waits for terminal status on manual completion and clears completionRequested on idle', async () => {
    const view = mountPersistence({ status: 'connecting', sessionId: '', audioSessionIds: [], canSave: false })

    view.current.requestCompletion()
    await flush()
    expect(view.current.completionRequested).toBe(true)

    view.rerender({ status: 'idle' })
    await flush()
    expect(view.current.completionRequested).toBe(false)
    expect(view.saveHistory).not.toHaveBeenCalled()

    view.current.resetForNewSession()
    view.rerender({ status: 'recording', sessionId: 'cs-manual', audioSessionIds: ['cs-manual'], canSave: true })
    view.current.requestCompletion()
    await flush()
    expect(view.saveHistory).not.toHaveBeenCalled()

    view.rerender({ status: 'finished' })
    await flush()
    expect(view.current.completionRequested).toBe(false)
    expect(view.saveHistory).toHaveBeenCalledTimes(1)
    expect(view.current.savedHistoryId).toBe('hist-cs-manual')
  })

  it('does not update React state if the hook unmounts while saveConsumerHistory is in flight', async () => {
    const savePending = deferred<{ id: string; createdAt: string }>()
    const view = mountPersistence({ sessionId: 'cs-unmount', saveHistory: vi.fn(() => savePending.promise) })

    view.rerender({ status: 'finished' })
    await flush()
    view.unmount()
    savePending.resolve({ id: 'hist-unmount', createdAt: '2026-12-23T00:00:00Z' })
    await flush()

    expect(runtime.stateUpdatesAfterUnmount).toBe(0)
    expect(view.clearCheckpoint).toHaveBeenCalledWith('cs-unmount')
  })

  it('integrates combineDuoStatus, buildConsumerHistoryInput, and saveConsumerHistory across partial failure and slow-POST race', async () => {
    const requests: Array<{ path: string; body: Record<string, unknown>; response: Deferred<Response> }> = []
    const fetcher: ConsumerFetcher = (path, init) => {
      const response = deferred<Response>()
      requests.push({ path, body: JSON.parse(String(init?.body || '{}')) as Record<string, unknown>, response })
      return response.promise
    }

    let leftStatus: Status = 'recording'
    let rightStatus: Status = 'recording'
    let duoSessionIds = ['cs-L1', 'cs-R1']
    const buildDuo = () => {
      const combined = combineDuoStatus(leftStatus, rightStatus) as Status
      const sessionFailed = combined === 'error'
      return {
        ...buildConsumerHistoryInput({
          sessionId: duoSessionIds.join(':'),
          provider: 'luna',
          sourceLanguage: 'auto',
          targetLanguages: ['en', 'zh'],
          durationMs: 3200,
          rows: [{ id: 'b1', side: 'a', layoutLanguage: 'en', source: '你好', translations: { en: 'Hello' } }],
        }),
        abnormalExit: sessionFailed,
        completionReason: sessionFailed ? 'client_error' : 'client_stopped',
      }
    }

    const view = mountPersistence({
      status: combineDuoStatus(leftStatus, rightStatus) as Status,
      sessionId: duoSessionIds.join(':'),
      audioSessionIds: duoSessionIds,
      buildInput: buildDuo,
      saveHistory: (input) => saveConsumerHistory(input, fetcher),
    })

    leftStatus = 'error'
    view.rerender({ status: combineDuoStatus(leftStatus, rightStatus) as Status })
    await flush()
    expect(requests).toHaveLength(0)

    rightStatus = 'finished'
    view.rerender({ status: combineDuoStatus(leftStatus, rightStatus) as Status })
    await flush()
    expect(requests).toHaveLength(1)
    expect(requests[0].path).toBe('/api/consumer/history')
    expect(requests[0].body).toMatchObject({ sessionId: 'cs-L1:cs-R1', abnormalExit: true, completionReason: 'client_error' })

    view.current.resetForNewSession()
    leftStatus = 'recording'
    rightStatus = 'recording'
    duoSessionIds = ['cs-L2', 'cs-R2']
    view.rerender({ status: combineDuoStatus(leftStatus, rightStatus) as Status, sessionId: duoSessionIds.join(':'), audioSessionIds: duoSessionIds, buildInput: buildDuo })
    leftStatus = 'finished'
    rightStatus = 'finished'
    view.rerender({ status: combineDuoStatus(leftStatus, rightStatus) as Status })
    await flush()
    expect(requests).toHaveLength(2)
    expect(requests[1].body).toMatchObject({ sessionId: 'cs-L2:cs-R2', abnormalExit: false, completionReason: 'client_stopped' })

    requests[1].response.resolve(new Response(JSON.stringify({ id: 'srv-duo-2', createdAt: '2026-12-23T00:02:00Z' }), { status: 200 }))
    await new Promise((resolve) => setTimeout(resolve, 0))
    await flush()
    expect(view.current.savedHistoryId).toBe('srv-duo-2')

    requests[0].response.resolve(new Response(JSON.stringify({ id: 'srv-duo-1', createdAt: '2026-12-23T00:01:00Z' }), { status: 200 }))
    await new Promise((resolve) => setTimeout(resolve, 0))
    await flush()
    expect(view.current.savedHistoryId).toBe('srv-duo-2')
    expect(view.clearCheckpoint).toHaveBeenCalledWith('cs-L1:cs-R1')
    expect(view.clearCheckpoint).toHaveBeenCalledWith('cs-L2:cs-R2')
  })
})
