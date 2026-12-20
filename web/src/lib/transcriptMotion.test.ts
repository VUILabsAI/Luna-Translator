import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createTranscriptMotion } from './transcriptMotion'

type Listener = (event: { type: string; deltaY?: number; key?: string }) => void

function listenerTarget() {
  const listeners = new Map<string, Set<Listener>>()
  return {
    addEventListener(type: string, listener: Listener) {
      if (!listeners.has(type)) listeners.set(type, new Set())
      listeners.get(type)!.add(listener)
    },
    removeEventListener(type: string, listener: Listener) { listeners.get(type)?.delete(listener) },
    emit(type: string, event: Record<string, unknown> = {}) {
      listeners.get(type)?.forEach((listener) => listener({ type, ...event }))
    },
  }
}

// A scroll container with reduced motion, so following snaps instead of easing.
function createTranscript({ scrollHeight = 1000, clientHeight = 200 } = {}) {
  const win = {
    ...listenerTarget(),
    matchMedia: () => ({ matches: true, addEventListener() {}, removeEventListener() {} }),
    requestAnimationFrame: () => 0,
    cancelAnimationFrame() {},
    setTimeout,
    clearTimeout,
    ResizeObserver: class { observe() {} disconnect() {} },
  }
  let top = 0
  const element = {
    ...listenerTarget(),
    scrollHeight,
    clientHeight,
    style: { overflowAnchor: '' },
    ownerDocument: { defaultView: win },
    querySelector: () => null,
    querySelectorAll: () => [],
    get scrollTop() { return top },
    set scrollTop(value: number) { top = Math.max(0, Math.min(value, this.scrollHeight - this.clientHeight)) },
  }
  const bottom = () => element.scrollHeight - element.clientHeight
  // A user scroll moves the position and then fires `scroll`, as browsers do.
  const scrollTo = (value: number) => { element.scrollTop = value; element.emit('scroll') }
  return { element, win, bottom, scrollTo }
}

function setup() {
  const transcript = createTranscript()
  const changes: boolean[] = []
  const motion = createTranscriptMotion(transcript.element as unknown as HTMLElement, {
    onFollowingChange: (following) => changes.push(following),
  })
  motion.jump()
  return { ...transcript, motion, changes }
}

describe('createTranscriptMotion', () => {
  beforeEach(() => { vi.useFakeTimers() })
  afterEach(() => { vi.useRealTimers() })

  it('pauses on an upward scroll and stays paused while new captions arrive', () => {
    const { element, motion, changes, scrollTo } = setup()

    element.emit('wheel', { deltaY: -120 })
    scrollTo(500)
    element.scrollHeight += 300
    motion.update()
    vi.advanceTimersByTime(30_000)

    expect(changes).toEqual([false])
    expect(motion.following).toBe(false)
    expect(element.scrollTop).toBe(500)
  })

  it('keeps following when the reader scrolls down at the live tail', () => {
    const { element, motion, changes, bottom } = setup()

    element.emit('wheel', { deltaY: 120 })
    element.emit('keydown', { key: 'End' })
    element.scrollHeight += 300
    motion.update()

    expect(changes).toEqual([])
    expect(element.scrollTop).toBe(bottom())
  })

  it('resumes following once the reader scrolls back to the bottom', () => {
    const { element, motion, changes, bottom, scrollTo } = setup()

    element.emit('keydown', { key: 'PageUp' })
    scrollTo(300)
    scrollTo(bottom() - 10)

    expect(changes).toEqual([false, true])
    expect(motion.following).toBe(true)
  })

  it('returns to the live tail on request', () => {
    const { element, motion, changes, bottom, scrollTo } = setup()

    element.emit('wheel', { deltaY: -120 })
    scrollTo(100)
    element.scrollHeight += 300
    motion.followLive()

    expect(changes).toEqual([false, true])
    expect(element.scrollTop).toBe(bottom())
  })

  it('treats a tap as neither leaving nor returning to the tail', () => {
    const { element, win, motion, changes, scrollTo } = setup()

    element.emit('pointerdown')
    win.emit('pointerup')
    expect(changes).toEqual([])

    element.emit('wheel', { deltaY: -120 })
    scrollTo(100)
    element.emit('pointerdown')
    win.emit('pointerup')

    expect(changes).toEqual([false])
    expect(motion.following).toBe(false)
    expect(element.scrollTop).toBe(100)
  })

  it('pauses when a touch scroll ends away from the tail', () => {
    const { element, win, motion, changes } = setup()

    element.emit('pointerdown')
    element.scrollTop = 200
    win.emit('pointercancel')

    expect(changes).toEqual([false])
    expect(motion.following).toBe(false)
  })
})
