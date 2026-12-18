import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { observeSharePCM } from '@simultrans/core/liveShareAudio'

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
      if (!existing || this.depsChanged(existing.deps, item.deps)) {
        toRun.push(item)
      }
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

const consumerFetchMock = vi.fn<(input: string, init?: RequestInit) => Promise<Response>>()
vi.mock('@simultrans/ui-shared/src/lib/consumerSession', () => ({
  consumerFetch: (input: string, init?: RequestInit) => consumerFetchMock(input, init),
}))

import { existingLiveShare, forgetLiveShare, useLiveSharing, type LivePublishStatus, type ShareSnapshot } from './useLiveSharing'

const makeSnapshot = (sessionId: string, sourceText = `hello from ${sessionId}`): ShareSnapshot => ({
  sessionId,
  sourceLanguage: 'en',
  targetLanguage: 'zh',
  durationMs: 1000,
  sourceText,
  translationText: `translated ${sessionId}`,
  units: [],
})

const jsonResponse = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } })

function mountUseLiveSharing(initialSnapshot: ShareSnapshot | undefined, initialStatus: LivePublishStatus = 'live') {
  let props = { snapshot: initialSnapshot, status: initialStatus }
  let result!: ReturnType<typeof useLiveSharing>
  const render = () => {
    runtime.cursor = 0
    runtime.pendingEffects = []
    result = useLiveSharing(props.snapshot, props.status)
    runtime.flushEffects()
  }
  runtime.renderCurrent = render
  render()
  return {
    get current() { return result },
    rerender(snapshot: ShareSnapshot | undefined, status: LivePublishStatus = props.status) {
      props = { snapshot, status }
      render()
    },
    unmount() { runtime.unmount() },
  }
}

describe('useLiveSharing', () => {
  beforeEach(() => {
    runtime.reset()
    consumerFetchMock.mockReset()
    vi.useFakeTimers()
    vi.stubGlobal('window', { location: new URL('https://luna.example.com') })
  })

  afterEach(() => {
    runtime.unmount()
    forgetLiveShare('tok-a')
    forgetLiveShare('tok-b')
    forgetLiveShare('tok-410')
    forgetLiveShare('tok-404')
    forgetLiveShare('tok-503')
    forgetLiveShare('tok-ended')
    vi.useRealTimers()
    vi.unstubAllGlobals()
  })

  it('ignores an in-flight create() response after sessionId changes so session B never publishes to session A link', async () => {
    let resolveCreate!: (response: Response) => void
    const putCalls: Array<{ url: string; body: { snapshot: ShareSnapshot; status: string; audio: unknown[] } }> = []

    consumerFetchMock.mockImplementation((url, init) => {
      if (init?.method === 'POST') {
        return new Promise<Response>((resolve) => { resolveCreate = resolve })
      }
      if (init?.method === 'PUT') {
        putCalls.push({ url, body: JSON.parse(String(init.body)) })
        return Promise.resolve(jsonResponse({ status: 'ended' }))
      }
      throw new Error(`unexpected request: ${url}`)
    })

    const hook = mountUseLiveSharing(makeSnapshot('session-a', 'session A secret'))
    const createPromise = hook.current.create()

    // Switch to session B while session A's POST is still in flight.
    hook.rerender(makeSnapshot('session-b', 'session B private text'))
    observeSharePCM({ sessionId: 'session-b', kind: 'output-zh', audio: 'AQACAA==', sampleRate: 24000 })

    resolveCreate(jsonResponse({ token: 'tok-a', path: '/s/tok-a', expiresAt: '2026-12-31T00:00:00Z' }))
    const created = await createPromise
    await vi.advanceTimersByTimeAsync(1500)

    expect(created).toBeUndefined()
    expect(hook.current.link).toBeUndefined()
    expect(hook.current.busy).toBe(false)
    expect(existingLiveShare('session-a')).toBeUndefined()
    expect(existingLiveShare('session-b')).toBeUndefined()
    for (const call of putCalls) {
      expect(call.body.snapshot.sessionId).toBe('session-a')
      expect(call.body.status).toBe('ended')
      expect(call.body.audio).toEqual([])
    }
  })

  it('never publishes session B snapshot to session A link when switching sessions with an active share', async () => {
    const putCalls: Array<{ url: string; body: { snapshot: ShareSnapshot; status: string } }> = []
    consumerFetchMock.mockImplementation((url, init) => {
      if (init?.method === 'POST') {
        return Promise.resolve(jsonResponse({ token: 'tok-a', path: '/s/tok-a', expiresAt: '2026-12-31T00:00:00Z' }))
      }
      if (init?.method === 'PUT') {
        const parsed = JSON.parse(String(init.body)) as { snapshot: ShareSnapshot; status: string }
        putCalls.push({ url, body: parsed })
        return Promise.resolve(jsonResponse({ status: parsed.status }))
      }
      throw new Error(`unexpected request: ${url}`)
    })

    const hook = mountUseLiveSharing(makeSnapshot('session-a'))
    const created = await hook.current.create()
    expect(created?.token).toBe('tok-a')
    await vi.advanceTimersByTimeAsync(0)

    hook.rerender(makeSnapshot('session-b'))
    await vi.advanceTimersByTimeAsync(1500)

    expect(hook.current.link).toBeUndefined()
    expect(putCalls.length).toBeGreaterThanOrEqual(2)
    for (const call of putCalls) {
      expect(call.body.snapshot.sessionId).toBe('session-a')
    }
    expect(putCalls.at(-1)?.body.status).toBe('ended')
  })

  it.each([
    [410, 'tok-410'],
    [404, 'tok-404'],
  ])('terminates publishing cleanly on HTTP %i without retrying every 500 ms', async (status, token) => {
    let putCount = 0
    consumerFetchMock.mockImplementation((url, init) => {
      if (init?.method === 'POST') {
        return Promise.resolve(jsonResponse({ token, path: `/s/${token}`, expiresAt: '2026-12-31T00:00:00Z' }))
      }
      if (init?.method === 'PUT') {
        putCount += 1
        return Promise.resolve(jsonResponse({ error: 'gone' }, status))
      }
      throw new Error(`unexpected request: ${url}`)
    })

    const hook = mountUseLiveSharing(makeSnapshot(`session-${status}`))
    await hook.current.create()
    await vi.advanceTimersByTimeAsync(0)

    expect(putCount).toBe(1)
    expect(hook.current.stopped).toBe(true)
    expect(hook.current.error).toBe('分享链接已失效')
    expect(existingLiveShare(`session-${status}`)).toBeUndefined()

    observeSharePCM({ sessionId: `session-${status}`, kind: 'output-zh', audio: 'AQACAA==', sampleRate: 24000 })
    await vi.advanceTimersByTimeAsync(5000)
    expect(putCount).toBe(1)

    await hook.current.finish()
    expect(putCount).toBe(1)

    hook.unmount()
    await vi.advanceTimersByTimeAsync(1000)
    expect(putCount).toBe(1)
  })

  it('continues retrying transient 503 errors and recovers on 200', async () => {
    let putCount = 0
    consumerFetchMock.mockImplementation((url, init) => {
      if (init?.method === 'POST') {
        return Promise.resolve(jsonResponse({ token: 'tok-503', path: '/s/tok-503', expiresAt: '2026-12-31T00:00:00Z' }))
      }
      if (init?.method === 'PUT') {
        putCount += 1
        if (putCount === 1) return Promise.resolve(jsonResponse({ error: 'temporary' }, 503))
        return Promise.resolve(jsonResponse({ status: 'live' }))
      }
      throw new Error(`unexpected request: ${url}`)
    })

    const hook = mountUseLiveSharing(makeSnapshot('session-503'))
    await hook.current.create()
    await vi.advanceTimersByTimeAsync(0)
    expect(putCount).toBe(1)
    expect(hook.current.stopped).toBe(false)
    expect(hook.current.error).toBe('分享连接中断，正在重试')

    await vi.advanceTimersByTimeAsync(500)
    expect(putCount).toBe(2)
    expect(hook.current.error).toBe('')
    expect(hook.current.stopped).toBe(false)
  })

  it('clears the 500 ms timer once the server returns status ended', async () => {
    let putCount = 0
    consumerFetchMock.mockImplementation((url, init) => {
      if (init?.method === 'POST') {
        return Promise.resolve(jsonResponse({ token: 'tok-ended', path: '/s/tok-ended', expiresAt: '2026-12-31T00:00:00Z' }))
      }
      if (init?.method === 'PUT') {
        putCount += 1
        return Promise.resolve(jsonResponse({ status: 'ended' }))
      }
      throw new Error(`unexpected request: ${url}`)
    })

    const hook = mountUseLiveSharing(makeSnapshot('session-ended'))
    await hook.current.create()
    await vi.advanceTimersByTimeAsync(0)
    expect(putCount).toBe(1)
    expect(hook.current.stopped).toBe(true)
    expect(vi.getTimerCount()).toBe(0)

    await vi.advanceTimersByTimeAsync(5000)
    expect(putCount).toBe(1)
  })

  it('does not let a stale create() failure from session A clobber session B state', async () => {
    let resolveA!: (response: Response) => void
    let resolveB!: (response: Response) => void
    let postIndex = 0
    consumerFetchMock.mockImplementation((url, init) => {
      if (init?.method === 'POST') {
        postIndex += 1
        return new Promise<Response>((resolve) => {
          if (postIndex === 1) resolveA = resolve
          else resolveB = resolve
        })
      }
      if (init?.method === 'PUT') {
        return Promise.resolve(jsonResponse({ status: 'live' }))
      }
      throw new Error(`unexpected request: ${url}`)
    })

    const hook = mountUseLiveSharing(makeSnapshot('session-a'))
    const createA = hook.current.create()

    hook.rerender(makeSnapshot('session-b'))
    const createB = hook.current.create()
    await Promise.resolve()
    expect(hook.current.busy).toBe(true)

    resolveA(jsonResponse({ error: 'server error' }, 500))
    expect(await createA).toBeUndefined()
    expect(hook.current.error).toBe('')
    expect(hook.current.busy).toBe(true)

    resolveB(jsonResponse({ token: 'tok-b', path: '/s/tok-b', expiresAt: '2026-12-31T00:00:00Z' }))
    const createdB = await createB
    expect(createdB?.token).toBe('tok-b')
    expect(hook.current.link?.token).toBe('tok-b')
    expect(hook.current.busy).toBe(false)
    expect(hook.current.error).toBe('')
  })
})
