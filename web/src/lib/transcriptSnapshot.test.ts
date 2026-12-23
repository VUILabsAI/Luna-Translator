import { describe, expect, it } from 'vitest'
import { nextTranslationSnapshot } from '@simultrans/ui-shared/src/lib/transcript'

describe('nextTranslationSnapshot', () => {
  it('replaces provisional text with a shorter authoritative cumulative translation_done', () => {
    expect(
      nextTranslationSnapshot(
        'Pay fifteen tomorrow',
        { type: 'translation_done', text: 'Pay fifty', segmentText: 'Pay fifty' },
        false,
      ),
    ).toBe('Pay fifty')

    expect(
      nextTranslationSnapshot(
        'Pay fifteen tomorrow',
        { type: 'translation_done', text: 'Pay fifteen', segmentText: 'Pay fifteen' },
        false,
      ),
    ).toBe('Pay fifteen')
  })

  it('replaces provisional text when a shorter correction is not a unit inside the snapshot even with preservation enabled', () => {
    expect(
      nextTranslationSnapshot(
        'Pay fifteen tomorrow',
        { type: 'translation_done', text: 'Pay fifty', segmentText: 'Pay fifty' },
        true,
      ),
    ).toBe('Pay fifty')

    expect(
      nextTranslationSnapshot(
        '明天付十五块钱',
        { type: 'translation_done', text: '付五十块', segmentText: '付五十块' },
        true,
      ),
    ).toBe('付五十块')
  })

  it('does not confuse mid-word substrings with segment-only confirmations', () => {
    expect(
      nextTranslationSnapshot(
        'Pay fifteen',
        { type: 'translation_done', text: 'ten', segmentText: 'ten' },
        true,
      ),
    ).toBe('ten')

    expect(
      nextTranslationSnapshot(
        'I saw a caterpillar',
        { type: 'translation_done', text: 'cat', segmentText: 'cat' },
        true,
      ),
    ).toBe('cat')
  })

  it('preserves a longer cumulative snapshot when a segment-only translation_done confirms one unit inside it', () => {
    expect(
      nextTranslationSnapshot(
        'Good morning. Nice to meet you.',
        { type: 'translation_done', text: 'Nice to meet you.', segmentText: 'Nice to meet you.' },
        true,
      ),
    ).toBe('Good morning. Nice to meet you.')

    expect(
      nextTranslationSnapshot(
        'Good morning. Nice to meet you.',
        { type: 'translation_done', text: 'Good morning.', segmentText: 'Good morning.' },
        true,
      ),
    ).toBe('Good morning. Nice to meet you.')

    expect(
      nextTranslationSnapshot(
        '早上好。很高兴见到你。',
        { type: 'translation_done', text: '很高兴见到你。', segmentText: '很高兴见到你。' },
        true,
      ),
    ).toBe('早上好。很高兴见到你。')

    expect(
      nextTranslationSnapshot(
        'I saw a caterpillar and a cat.',
        { type: 'translation_done', text: 'cat', segmentText: 'cat' },
        true,
      ),
    ).toBe('I saw a caterpillar and a cat.')
  })

  it('applies multi-unit cumulative translation_done and delta events directly', () => {
    expect(
      nextTranslationSnapshot(
        'Good morning. Pay fifteen tomorrow',
        { type: 'translation_done', text: 'Good morning. Pay fifty', segmentText: 'Pay fifty' },
        true,
      ),
    ).toBe('Good morning. Pay fifty')

    expect(
      nextTranslationSnapshot(
        'Hello ',
        { type: 'translation_delta', text: 'world' },
        true,
      ),
    ).toBe('Hello world')

    expect(
      nextTranslationSnapshot(
        '  Hello   world.  ',
        { type: 'translation_done', text: 'Hello world.', segmentText: 'Hello world.' },
        true,
      ),
    ).toBe('Hello world.')
  })
})
