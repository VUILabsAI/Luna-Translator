import { beforeEach, describe, expect, it, vi } from 'vitest'
import type { ReactElement, ReactNode } from 'react'
import ShowcaseCombobox from './ShowcaseCombobox'

const hooks = vi.hoisted(() => ({ cursor: 0, slots: [] as unknown[], effects: [] as (() => unknown)[] }))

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
  useId: () => 'list',
  useEffect(effect: () => unknown, deps: unknown[]) {
    const index = hooks.cursor++
    const previous = hooks.slots[index] as unknown[] | undefined
    if (previous && deps.every((dep, i) => Object.is(dep, previous[i]))) return
    hooks.slots[index] = deps
    hooks.effects.push(effect)
  },
}))

type Props = {
  children?: ReactNode
  role?: string
  'aria-expanded'?: boolean
  onKeyDown?: (event: unknown) => void
  onPointerMove?: () => void
}

function elements(node: ReactNode): ReactElement<Props>[] {
  if (Array.isArray(node)) return node.flatMap(elements)
  if (!node || typeof node !== 'object' || !('props' in node)) return []
  const element = node as ReactElement<Props>
  return [element, ...elements(element.props.children)]
}

const options = Array.from({ length: 12 }, (_, index) => ({ value: `mic${index}`, label: `Mic ${index}` }))
const scrolledTo: string[] = []

function render() {
  let all: ReactElement<Props>[] = []
  // A second pass shows the state that the effects of the first one set.
  for (let pass = 0; pass < 2; pass += 1) {
    hooks.cursor = 0
    all = elements(ShowcaseCombobox({
      ariaLabel: 'Input device',
      className: '',
      options,
      value: 'mic0',
      onChange: vi.fn(),
      renderTrigger: () => null,
    }))
    hooks.effects.splice(0).forEach((effect) => effect())
  }
  return {
    trigger: all.find((element) => element.props.role === 'combobox')!.props,
    options: all.filter((element) => element.props.role === 'option').map((element) => element.props),
  }
}

function press(key: string) {
  render().trigger.onKeyDown!({ key, preventDefault: vi.fn() })
  return render()
}

describe('ShowcaseCombobox', () => {
  beforeEach(() => {
    hooks.slots = []
    scrolledTo.length = 0
    vi.stubGlobal('document', {
      addEventListener: vi.fn(),
      getElementById: (id: string) => ({ scrollIntoView: () => { scrolledTo.push(id) } }),
    })
  })

  it('scrolls to the option reached with the keyboard, but not to the one under the pointer', () => {
    press('ArrowDown')
    press('End')
    expect(scrolledTo.at(-1)).toBe('list-option-11')

    scrolledTo.length = 0
    render().options[5].onPointerMove!()
    render()
    expect(scrolledTo).toEqual([])
  })

  it('closes when Tab moves on to the next control', () => {
    expect(press('ArrowDown').trigger['aria-expanded']).toBe(true)
    expect(press('Tab').trigger['aria-expanded']).toBe(false)
  })
})
