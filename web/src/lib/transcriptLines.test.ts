import { describe, expect, it } from 'vitest'
import {
  cumulativeTranscriptSegments,
  emptyCumulativeTranscriptState,
  reconcileCumulativeTranscript,
  reconcileStreamingTranslationSegments,
  splitCompletedSentences,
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

  it.each([
    ['He lives in St. Louis. He met Dr. Smith.', ['He lives in St. Louis.', 'He met Dr. Smith.']],
    ['The U.S. sells tools, e.g. hammers. Good.', ['The U.S. sells tools, e.g. hammers.', 'Good.']],
    ['He has a Ph.D. in physics. Yes.', ['He has a Ph.D. in physics.', 'Yes.']],
    ['Acme Inc., Ltd. and Co. agreed. OK.', ['Acme Inc., Ltd. and Co. agreed.', 'OK.']],
    ['See No. 5 on Jan. 5 again. Thanks.', ['See No. 5 on Jan. 5 again.', 'Thanks.']],
  ])('does not end a sentence at an abbreviation: %s', (text, lines) => {
    expect(splitTranscriptLines(text)).toEqual(lines)
  })

  it.each([
    ['The answer is no. He left.', ['The answer is no.', 'He left.']],
    ['Did he? No. 5 people left.', ['Did he?', 'No.', '5 people left.']],
    ['She works at Apple Inc. He left.', ['She works at Apple Inc.', 'He left.']],
    ['Tea, milk, etc. He left.', ['Tea, milk, etc.', 'He left.']],
    ['Take vitamin C. It helps.', ['Take vitamin C.', 'It helps.']],
    ["On the 1st. She didn't.Then he left.", ['On the 1st.', "She didn't.", 'Then he left.']],
    ['"He is a Dr." She left.', ['"He is a Dr."', 'She left.']],
  ])('still ends a sentence at a period that only looks like an abbreviation: %s', (text, lines) => {
    expect(splitTranscriptLines(text)).toEqual(lines)
  })

  // The next character cannot tell these from "St. Louis" and "U.S. Army".
  it.each(['I live on Main St. He left.', 'He moved to the U.S. He left.'])('keeps %s in one row', (text) => {
    expect(splitTranscriptLines(text)).toEqual([text])
  })
})

describe('a period inside a name', () => {
  const sentences = (text: string) => {
    const { completed, remainder } = splitCompletedSentences(text)
    return remainder ? [...completed, remainder] : completed
  }

  it.each([
    ['Visit openai.com for details. Thanks.', ['Visit openai.com for details.', 'Thanks.']],
    ['Email bob@acme.co.uk today. Thanks.', ['Email bob@acme.co.uk today.', 'Thanks.']],
    ['We use Node.js and Next.js. It works.', ['We use Node.js and Next.js.', 'It works.']],
    ['Edit .env and config.yaml first. Then run it.', ['Edit .env and config.yaml first.', 'Then run it.']],
    ['The .NET team is here. Good.', ['The .NET team is here.', 'Good.']],
    ['请访问 openai.com 查看。谢谢。', ['请访问 openai.com 查看。', '谢谢。']],
  ])('does not end a sentence: %s', (text, lines) => {
    expect(splitTranscriptLines(text)).toEqual(lines)
    expect(sentences(text)).toEqual(lines)
  })

  it.each([
    ['It ended.Then we left.', ['It ended.', 'Then we left.']],
    ['We met at openai.com. then we left', ['We met at openai.com.', 'then we left']],
    ['Wait...what? No.', ['Wait...', 'what?', 'No.']],
  ])('is not one that only lacks a space, or a run of periods: %s', (text, lines) => {
    expect(splitTranscriptLines(text)).toEqual(lines)
    expect(sentences(text)).toEqual(lines)
  })

  it('keeps one row while the text arrives letter by letter', () => {
    const text = 'Hi. Visit openai.com now. Bye.'
    let rows: ReturnType<typeof reconcileStreamingTranslationSegments> = []
    let source = emptyCumulativeTranscriptState()
    for (let end = 1; end <= text.length; end += 1) {
      rows = reconcileStreamingTranslationSegments(rows, text.slice(0, end), end, 'row')
      source = reconcileCumulativeTranscript(source, { text: text.slice(0, end), receivedAtMs: end }, 'source')
    }
    const expected = ['Hi.', 'Visit openai.com now.', 'Bye.']
    expect(rows.map((row) => row.text)).toEqual(expected)
    expect(cumulativeTranscriptSegments(source).map((segment) => segment.text)).toEqual(expected)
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

  it('keeps one row while a sentence grows past an abbreviation', () => {
    let rows: ReturnType<typeof reconcileStreamingTranslationSegments> = []
    const grow = (text: string, receivedAtMs: number) => {
      rows = reconcileStreamingTranslationSegments(rows, text, receivedAtMs, 'row')
      return rows.map(({ id, text, startMs, endMs }) => [id, text, startMs, endMs])
    }
    expect(grow('He lives in St.', 100)).toEqual([['row-0', 'He lives in St.', 100, 100]])
    expect(grow('He lives in St. L', 200)).toEqual([['row-0', 'He lives in St. L', 100, 200]])
    expect(grow('He lives in St. Louis. He is', 300)).toEqual([
      ['row-0', 'He lives in St. Louis.', 100, 300],
      ['row-1', 'He is', 300, 300],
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
