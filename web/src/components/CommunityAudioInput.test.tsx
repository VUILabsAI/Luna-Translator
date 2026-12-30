import { beforeEach, describe, expect, it, vi } from 'vitest'
import type { ReactElement, ReactNode } from 'react'
import { CommunityAudioProvider, useAudioStartGuard } from './CommunityAudioInput'

const hooks = vi.hoisted(() => ({ cursor: 0, slots: [] as unknown[] }))

vi.mock('../lib/AppLanguageProvider', () => ({
  useAppLanguage: () => ({ translate: (source: string) => source }),
}))

vi.mock('react', async (importOriginal) => ({
  ...await importOriginal<typeof import('react')>(),
  useState<T>(initial: T) {
    const index = hooks.cursor++
    if (!(index in hooks.slots)) hooks.slots[index] = initial
    return [hooks.slots[index], (next: T) => { hooks.slots[index] = next }]
  },
  useRef<T>(initial: T) {
    const index = hooks.cursor++
    if (!(index in hooks.slots)) hooks.slots[index] = { current: initial }
    return hooks.slots[index]
  },
  useMemo<T>(create: () => T) { return create() },
}))

type Props = { children?: ReactNode; value?: unknown; disabled?: boolean; role?: string; type?: string; onChange?: (event: unknown) => void }

function elements(node: ReactNode): ReactElement<Props>[] {
  if (Array.isArray(node)) return node.flatMap(elements)
  if (!node || typeof node !== 'object' || !('props' in node)) return []
  const element = node as ReactElement<Props>
  return [element, ...elements(element.props.children)]
}

function render() {
  hooks.cursor = 0
  const provider = CommunityAudioProvider({ children: null }) as ReactElement<Props>
  const all = elements(provider)
  const text = (role: string) => {
    const children = all.find(element => element.props.role === role)?.props.children
    return Array.isArray(children) ? children.join('') : children ?? ''
  }
  const context = provider.props.value as { pcm: Int16Array | null; blocked: string; selection: number; setBusy: (busy: boolean) => void }
  const guard = useAudioStartGuard(context)
  return {
    context,
    guard,
    input: all.find(element => element.props.type === 'file')!.props,
    select: all.find(element => element.type === 'select')!.props,
    pick: (file: unknown) => {
      const input = { files: [file], value: 'C:\\fakepath\\picked.wav' }
      all.find(element => element.props.type === 'file')!.props.onChange!({ target: input })
      return input
    },
    status: text('status'),
    alert: text('alert'),
  }
}

function wav(name: string, samples: number[]) {
  const bytes = new Uint8Array(44 + samples.length * 2)
  const view = new DataView(bytes.buffer)
  bytes.set(new TextEncoder().encode('RIFF'), 0)
  view.setUint32(4, bytes.length - 8, true)
  bytes.set(new TextEncoder().encode('WAVEfmt '), 8)
  view.setUint32(16, 16, true)
  view.setUint16(20, 1, true)
  view.setUint16(22, 1, true)
  view.setUint32(24, 16000, true)
  view.setUint32(28, 32000, true)
  view.setUint16(32, 2, true)
  view.setUint16(34, 16, true)
  bytes.set(new TextEncoder().encode('data'), 36)
  view.setUint32(40, samples.length * 2, true)
  samples.forEach((sample, index) => view.setInt16(44 + index * 2, sample, true))
  return { name, size: bytes.length, arrayBuffer: async () => bytes.buffer }
}

const broken = { name: 'b.wav', size: 4, arrayBuffer: async () => new ArrayBuffer(4) }
const settle = () => new Promise(resolve => setTimeout(resolve))

describe('CommunityAudioProvider', () => {
  it('disables both audio controls only while busy', () => {
    render().context.setBusy(true)
    expect(render().input.disabled).toBe(true)
    expect(render().select.disabled).toBe(true)
    render().context.setBusy(false)
    expect(render().input.disabled).toBe(false)
    expect(render().select.disabled).toBe(false)
  })

  beforeEach(() => {
    hooks.slots = []
    vi.stubGlobal('window', { location: { pathname: '/' } })
  })

  it('blocks Start when a valid WAV is replaced by an unusable one', async () => {
    render().pick(wav('a.wav', [1, 2, 3]))
    await settle()
    expect(render().context).toMatchObject({ pcm: new Int16Array([1, 2, 3]), blocked: '' })
    expect(render().status).toContain('a.wav')

    render().pick(broken)
    await settle()
    const view = render()
    expect(view.context.pcm).toBeNull()
    expect(view.context.blocked).toContain('b.wav')
    expect(view.alert).toBe(view.context.blocked)
    expect(view.status).toBe('')
    expect(view.select.value).toBe('file')

    view.select.onChange!({})
    expect(render().context).toMatchObject({ pcm: null, blocked: '' })
    expect(render().select.value).toBe('microphone')
  })

  it('empties the file field after each choice, so the same WAV can be chosen again', async () => {
    // A browser fires no change event when the chosen file is the one the field already holds.
    expect(render().pick(broken).value).toBe('')
    await settle()
    expect(render().alert).toContain('b.wav')

    expect(render().pick(wav('a.wav', [1, 2])).value).toBe('')
    await settle()
    render().select.onChange!({})
    render().pick(wav('a.wav', [1, 2]))
    await settle()
    expect(render().context).toMatchObject({ pcm: new Int16Array([1, 2]), blocked: '' })
  })

  it('blocks Start while a WAV is being read, and keeps the latest choice', async () => {
    let finish: (buffer: ArrayBuffer) => void = () => undefined
    render().pick({ name: 'slow.wav', size: 4, arrayBuffer: () => new Promise<ArrayBuffer>(resolve => { finish = resolve }) })
    expect(render().context.blocked).toContain('slow.wav')

    render().pick(wav('fast.wav', [7]))
    await settle()
    finish(new ArrayBuffer(4))
    await settle()
    expect(render().context).toMatchObject({ pcm: new Int16Array([7]), blocked: '' })
    expect(render().status).toContain('fast.wav')
  })

  it('scopes Start-blocked notice to the selection where Start was attempted', async () => {
    render().pick(broken)
    await settle()
    const first = render()
    expect(first.guard.notice).toBe('')
    expect(first.guard.checkStart()).toBe(false)
    expect(render().guard.notice).toContain('b.wav')

    const anotherBroken = { name: 'c.wav', size: 4, arrayBuffer: async () => new ArrayBuffer(4) }
    render().pick(anotherBroken)
    expect(render().guard.notice).toBe('')
    await settle()
    expect(render().context.blocked).toContain('c.wav')
    expect(render().guard.notice).toBe('')

    let finish: (buffer: ArrayBuffer) => void = () => undefined
    render().pick({ name: 'd.wav', size: 4, arrayBuffer: () => new Promise<ArrayBuffer>(resolve => { finish = resolve }) })
    const loading = render()
    expect(loading.guard.checkStart()).toBe(false)
    expect(render().guard.notice).toContain('正在读取')

    finish(new ArrayBuffer(4))
    await settle()
    expect(render().guard.notice).toContain('不是 WAV 文件')

    render().select.onChange!({})
    const mic = render()
    expect(mic.guard.notice).toBe('')
    expect(mic.guard.checkStart()).toBe(true)
  })
})
