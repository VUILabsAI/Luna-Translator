import { renderToStaticMarkup } from 'react-dom/server'
import { describe, expect, it } from 'vitest'
import { ShowcaseTypewriterText } from './ShowcaseTypewriterText'

function caption(text: string, confirmed?: string) {
  return renderToStaticMarkup(
    <ShowcaseTypewriterText text={text} confirmed={confirmed} enabled={false} onProgress={() => {}} />,
  )
}

describe('live caption revisions', () => {
  it('keeps the confirmed prefix at full contrast as the draft changes', () => {
    for (const tail of ['下', '下午好', '🌙']) {
      expect(caption('你好。' + tail, '你好。')).toContain('你好。<span class="caption-draft">' + tail + '</span>')
    }
  })

  it('does not treat a revised prefix as confirmed or lose any of the text', () => {
    expect(caption('Nice weather', 'Night')).toContain('<span class="caption-draft">Nice weather</span>')
  })

  it('keeps a shorter visible prefix confirmed without revealing hidden text', () => {
    const visible = caption('Hello 🌙', 'Hello 🌙 tomorrow')
    expect(visible).toContain('Hello 🌙')
    expect(visible).not.toContain('tomorrow')
    expect(visible).not.toContain('caption-draft')
  })

  it('preserves playback highlights when the caption gains punctuation', () => {
    const html = renderToStaticMarkup(
      <ShowcaseTypewriterText
        text="Hello, world!"
        confirmed="Hello"
        playbackFragments={[{ text: 'Hello ', playing: false, status: 'played' }, { text: 'world', playing: true }]}
        enabled={false}
        onProgress={() => {}}
      />,
    )
    expect(html).toContain('is-played">Hello, </span>')
    expect(html).toContain('is-playing">world!</span>')
    expect(html).not.toContain('caption-draft')
    expect(html).not.toContain('data-live-caption')
  })

  it('distinguishes a first draft from a completed or historical caption', () => {
    expect(caption('Hello', '')).toContain('caption-draft')
    expect(caption('Hello', 'Hello')).not.toContain('caption-draft')
    expect(caption('Hello')).not.toContain('caption-draft')
  })
})
