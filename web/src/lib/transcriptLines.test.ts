import { describe, expect, it } from 'vitest'
import {
  reconcileStreamingTranslationSegments,
  splitTranscriptLines,
  translationUnitSeparator,
} from '@simultrans/ui-shared/src/lib/transcript'

describe('splitTranscriptLines', () => {
  it.each([
    ['What?! No way.', ['What?!', 'No way.']],
    ['Wait... what?', ['Wait...', 'what?']],
    ['真的？！太好了。', ['真的？！', '太好了。']],
    ['He asked "Why?!" Then left.', ['He asked "Why?!"', 'Then left.']],
  ])('keeps repeated end punctuation: %s', (text, lines) => {
    expect(splitTranscriptLines(text)).toEqual(lines)
  })

  it('keeps punctuation at the start of the text', () => {
    expect(splitTranscriptLines('...and then we left.')).toEqual(['...', 'and then we left.'])
  })

  it.each([
    ['كيف حالك؟ أنا بخير.', ['كيف حالك؟', 'أنا بخير.']],
    ['آپ کیسے ہیں؟ میں ٹھیک ہوں۔ شکریہ۔', ['آپ کیسے ہیں؟', 'میں ٹھیک ہوں۔', 'شکریہ۔']],
  ])('splits after Arabic and Urdu end punctuation: %s', (text, lines) => {
    expect(splitTranscriptLines(text)).toEqual(lines)
  })

  it.each([
    ['«Oui.» Il part.', ['«Oui.»', 'Il part.']],
    ['Er ging. »Hallo«', ['Er ging.', '»Hallo«']],
  ])('keeps » with its own sentence: %s', (text, lines) => {
    expect(splitTranscriptLines(text)).toEqual(lines)
  })

  it.each([
    ['Pay $3.50 now. Thanks.', ['Pay $3.50 now.', 'Thanks.']],
    ['He left. "Are you ok?" she asked.', ['He left.', '"Are you ok?"', 'she asked.']],
    ['第一句。第二句；还没说完', ['第一句。', '第二句；', '还没说完']],
    ['One\r\nTwo\nThree', ['One', 'Two', 'Three']],
    ['', []],
    [' \n ', []],
  ])('still splits %j as before', (text, lines) => {
    expect(splitTranscriptLines(text)).toEqual(lines)
  })
})

describe('reconcileStreamingTranslationSegments', () => {
  it('shows the whole translation and keeps one row while the punctuation grows', () => {
    const first = reconcileStreamingTranslationSegments([], 'What?', 100, 'row')
    const second = reconcileStreamingTranslationSegments(first, 'What?! No way...', 200, 'row')
    expect(second.map(({ id, text, startMs }) => ({ id, text, startMs }))).toEqual([
      { id: 'row-0', text: 'What?!', startMs: 100 },
      { id: 'row-1', text: 'No way...', startMs: 200 },
    ])
  })
})

describe('translationUnitSeparator', () => {
  it.each([
    ['ありがとう', 'ございます', ''],
    ['テスト', 'マイク', ''],
    ['これは', 'Luna', ''],
    ['你好', '世界', ''],
    ['人々', 'Luna', ''],
    ['ﾃｽﾄ', 'ﾏｲｸ', ''],
    ['𠀀', 'Luna', ''],
    ['안녕하세요', '여러분', ' '],
    ['hello', 'world', ' '],
  ])('joins %s and %s', (previous, next, separator) => {
    expect(translationUnitSeparator(previous, next)).toBe(separator)
  })
})
