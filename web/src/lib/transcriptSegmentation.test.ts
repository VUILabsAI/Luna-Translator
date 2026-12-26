import { describe, expect, it } from 'vitest'
import {
  segmentIdsForText,
  splitTranscriptPair,
  type TranscriptSegmentationPair,
} from '@simultrans/core/transcriptSegmentation'

const makePair = (overrides: Partial<TranscriptSegmentationPair> = {}): TranscriptSegmentationPair => ({
  id: 'u1',
  source: 'First sentence. Unmatched trailing words',
  translation: 'First sentence.',
  sourceFinal: false,
  committed: false,
  translationUnits: [
    { text: 'First sentence.', providerSegmentId: 'seg-1' },
    { text: 'Second   unit.', providerSegmentId: 'seg-2' },
  ],
  translationSegmentIds: ['seg-1', 'seg-2'],
  ...overrides,
})

describe('segmentIdsForText', () => {
  it('returns no segment IDs for empty or whitespace-only text', () => {
    const pair = makePair()
    expect(segmentIdsForText(pair, '')).toEqual([])
    expect(segmentIdsForText(pair, '   ')).toEqual([])
  })

  it('matches trimmed text against translation units', () => {
    const pair = makePair({
      translationUnits: [{ text: 'First sentence. Second sentence.', providerSegmentId: 'seg-1' }],
    })
    expect(segmentIdsForText(pair, '  First sentence.  ')).toEqual(['seg-1'])
  })
})

describe('splitTranscriptPair', () => {
  it('does not attach translation segment IDs to a source-only tail', () => {
    const pair = makePair({
      source: '第一句。第二句还没说完',
      translation: 'First sentence.',
      translationUnits: [{ text: 'First sentence.', providerSegmentId: 'seg-1' }],
      translationSegmentIds: ['seg-1'],
    })
    const parts = splitTranscriptPair(pair)
    expect(parts).toEqual([
      {
        id: 'u1:soft-0',
        source: '第一句。',
        translation: 'First sentence.',
        sourceOffset: 0,
        translationSegmentIds: ['seg-1'],
      },
      {
        id: 'u1:tail',
        source: '第二句还没说完',
        translation: '',
        sourceOffset: 4,
        translationSegmentIds: [],
      },
    ])
  })
})
