import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { ReactElement } from 'react'

type EffectEntry = { deps?: readonly unknown[]; cleanup?: void | (() => void) }

const runtime = {
  cursor: 0,
  states: [] as unknown[],
  refs: [] as { current: unknown }[],
  effects: [] as EffectEntry[],
  pendingEffects: [] as { index: number; create: () => void | (() => void); deps?: readonly unknown[] }[],
  dirty: false,
  renderCurrent: null as (() => void) | null,
  reset() {
    this.cursor = 0
    this.states = []
    this.refs = []
    this.effects = []
    this.pendingEffects = []
    this.dirty = false
    this.renderCurrent = null
  },
  depsChanged(prev?: readonly unknown[], next?: readonly unknown[]) {
    if (!prev || !next || prev.length !== next.length) return true
    return next.some((value, index) => !Object.is(value, prev[index]))
  },
  flushEffects() {
    const queued = this.pendingEffects.splice(0)
    const toRun: typeof queued = []
    for (const item of queued) {
      const existing = this.effects[item.index]
      if (!existing || this.depsChanged(existing.deps, item.deps)) toRun.push(item)
    }
    for (const item of toRun) {
      const existing = this.effects[item.index]
      if (existing && typeof existing.cleanup === 'function') existing.cleanup()
    }
    for (const item of toRun) {
      const cleanup = item.create()
      this.effects[item.index] = { deps: item.deps, cleanup }
    }
    if (this.dirty && this.renderCurrent) {
      this.dirty = false
      this.renderCurrent()
    }
  },
  unmount() {
    this.renderCurrent = null
    for (const entry of this.effects) {
      if (entry && typeof entry.cleanup === 'function') entry.cleanup()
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
  useEffect(create: () => void | (() => void), deps?: readonly unknown[]) {
    const index = runtime.cursor++
    runtime.pendingEffects.push({ index, create, deps })
  },
}))

const { drainMock, closeMock, ShowcaseFrameMock, SharedSessionReadyMock } = vi.hoisted(() => ({
  drainMock: vi.fn(async () => undefined),
  closeMock: vi.fn(async () => undefined),
  ShowcaseFrameMock: vi.fn(() => null),
  SharedSessionReadyMock: vi.fn(() => null),
}))

vi.mock('@simultrans/ui-shared/src/audio', () => ({
  createPCMStreamPlayer: async () => ({
    push: vi.fn(),
    setMuted: vi.fn(),
    setOutputDevice: vi.fn(async () => undefined),
    drain: drainMock,
    close: closeMock,
  }),
}))

vi.mock('./MultilingualShowcasePage', () => ({
  ShowcaseFrame: ShowcaseFrameMock,
  SoloTranscriptRow: () => null,
  ShowcaseTranslationList: () => null,
  readShowcaseFontSize: () => 'md',
  useTranscriptFollow: () => ({
    transcriptRef: { current: null },
    onScroll: () => undefined,
    onPointerDown: () => undefined,
    onPointerUp: () => undefined,
    onTextProgress: () => undefined,
  }),
}))

vi.mock('../components/SentenceFeedback', () => ({
  useSentenceFeedback: () => ({}),
}))

vi.mock('./SharedSessionPage', () => ({
  SharedSessionReady: SharedSessionReadyMock,
}))

import { SharedLiveSession } from './SharedLiveSession'
import type { SharedSessionData } from './SharedSessionPage'

const baseRecord: SharedSessionData['record'] = {
  id: 'hist-1',
  sessionId: 'sess-1',
  createdAt: '2026-12-18T00:00:00Z',
  durationMs: 1000,
  sourceLanguage: 'en',
  targetLanguage: 'zh',
  sourceText: 'Hello',
  translationText: '你好',
  units: [],
}

const initialData: SharedSessionData = {
  live: true,
  historyId: 'hist-1',
  expiresAt: '2026-12-31T00:00:00Z',
  aigcLabel: false,
  record: baseRecord,
}

const livePayload = (status: 'live' | 'paused' | 'reconnecting' | 'ended', cursor: number) =>
  new Response(
    JSON.stringify({
      record: baseRecord,
      status,
      cursor,
      targetLanguages: ['zh'],
      expiresAt: initialData.expiresAt,
      audio: [],
    }),
    { status: 200, headers: { 'Content-Type': 'application/json' } },
  )

function mountSharedLiveSession(token: string) {
  let element!: ReactElement<Record<string, unknown>>
  const render = () => {
    runtime.cursor = 0
    runtime.pendingEffects = []
    element = SharedLiveSession({ token, initial: initialData }) as ReactElement<Record<string, unknown>>
    runtime.flushEffects()
  }
  runtime.renderCurrent = render
  render()
  return {
    get element() { return element },
    unmount() { runtime.unmount() },
  }
}

describe('SharedLiveSession polling', () => {
  beforeEach(() => {
    runtime.reset()
    drainMock.mockReset().mockResolvedValue(undefined)
    closeMock.mockReset().mockResolvedValue(undefined)
    vi.useFakeTimers()
    vi.stubGlobal('window', { location: new URL('https://luna.example.com') })
  })

  afterEach(() => {
    runtime.unmount()
    vi.useRealTimers()
    vi.unstubAllGlobals()
  })

  it('stops polling once status transitions to ended while staying mounted to render SharedSessionReady', async () => {
    const fetchMock = vi.fn()
      .mockResolvedValueOnce(livePayload('live', 1))
      .mockResolvedValueOnce(livePayload('ended', 2))
    vi.stubGlobal('fetch', fetchMock)

    const mounted = mountSharedLiveSession('share-tok-1')
    await vi.advanceTimersByTimeAsync(0)
    expect(fetchMock).toHaveBeenCalledTimes(1)
    expect(fetchMock).toHaveBeenLastCalledWith('/api/shares/share-tok-1/live', expect.objectContaining({ cache: 'no-store' }))
    expect(mounted.element.type).toBe(ShowcaseFrameMock)

    // Enable listening before the live share ends so drain/close are exercised too.
    await (mounted.element.props.onMute as () => void)()
    await vi.advanceTimersByTimeAsync(0)

    // Next 500 ms poll receives status === 'ended'.
    await vi.advanceTimersByTimeAsync(500)
    expect(fetchMock).toHaveBeenCalledTimes(2)
    expect(fetchMock).toHaveBeenLastCalledWith('/api/shares/share-tok-1/live?after=1', expect.objectContaining({ cache: 'no-store' }))
    expect(drainMock).toHaveBeenCalledOnce()
    expect(closeMock).toHaveBeenCalledOnce()
    expect(mounted.element.type).toBe(SharedSessionReadyMock)

    // Remain mounted for 5 more seconds: no further polling requests should fire.
    await vi.advanceTimersByTimeAsync(5000)
    expect(fetchMock).toHaveBeenCalledTimes(2)
  })

  it('still stops polling on ended even if player drain rejects', async () => {
    drainMock.mockRejectedValueOnce(new Error('audio context closed'))
    const fetchMock = vi.fn().mockResolvedValueOnce(livePayload('ended', 1))
    vi.stubGlobal('fetch', fetchMock)

    const mounted = mountSharedLiveSession('share-tok-drain-err')
    await (mounted.element.props.onMute as () => void)()
    await vi.advanceTimersByTimeAsync(0)
    expect(fetchMock).toHaveBeenCalledTimes(1)
    expect(mounted.element.type).toBe(SharedSessionReadyMock)

    await vi.advanceTimersByTimeAsync(3000)
    expect(fetchMock).toHaveBeenCalledTimes(1)
  })

  it('continues polling while live and stops cleanly on unmount', async () => {
    const fetchMock = vi.fn()
      .mockResolvedValueOnce(livePayload('live', 1))
      .mockResolvedValueOnce(livePayload('live', 2))
    vi.stubGlobal('fetch', fetchMock)

    const mounted = mountSharedLiveSession('share-tok-live')
    await vi.advanceTimersByTimeAsync(0)
    expect(fetchMock).toHaveBeenCalledTimes(1)

    await vi.advanceTimersByTimeAsync(500)
    expect(fetchMock).toHaveBeenCalledTimes(2)

    mounted.unmount()
    await vi.advanceTimersByTimeAsync(3000)
    expect(fetchMock).toHaveBeenCalledTimes(2)
  })
})
