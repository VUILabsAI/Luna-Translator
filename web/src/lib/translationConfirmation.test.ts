import { describe, expect, it } from 'vitest'
import { confirmedTranslationPrefix, nextTranslationSnapshot } from '@simultrans/ui-shared/src/lib/transcript'

function done(
  snapshot: string, text: string, segmentId: string,
  previous = '', previousId?: string, segmentText = text,
) {
  const event = { type: 'translation_done', text, segmentId, segmentText }
  const next = nextTranslationSnapshot(snapshot, event, true)
  return confirmedTranslationPrefix(next, event, previous, previousId)
}

describe('live translation confirmations', () => {
  it('matches a complete word and keeps the original spacing before the draft', () => {
    expect(done('I saw a caterpillar and a cat today', 'cat', '1')).toBe('I saw a caterpillar and a cat')
    expect(done('  Hello\t  world. 🌙 Next', 'Hello world.', '1')).toBe('  Hello\t  world.')
  })

  it('continues after a confirmed prefix with different whitespace and emoji widths', () => {
    const snapshot = ' 🌙  Good morning.\tGood  morning. Draft'
    const first = done(snapshot, '🌙 Good morning.', '1')
    expect(first).toBe(' 🌙  Good morning.')
    expect(done(snapshot, 'Good morning.', '2', first, '1')).toBe(' 🌙  Good morning.\tGood  morning.')
  })

  it('distinguishes a repeated unit from a duplicate delivery of the same segment', () => {
    const text = '好🌙好🌙继续'
    const first = done(text, '好🌙', '1')
    expect(first).toBe('好🌙')
    expect(done(text, '好🌙', '1', first, '1')).toBe(first)
    expect(done(text, '好🌙', '2', first, '1')).toBe('好🌙好🌙')
  })

  it('accepts a cumulative correction and keeps a repeated confirmation stable', () => {
    const corrected = done(
      'Good morning. Pay fifteen tomorrow', 'Good morning. Pay fifty', '2', 'Good morning.', '1', 'Pay fifty',
    )
    expect(corrected).toBe('Good morning. Pay fifty')
    expect(done(corrected, corrected, '2', corrected, '2', 'Pay fifty')).toBe(corrected)
  })
})
