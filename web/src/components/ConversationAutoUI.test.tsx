import { renderToStaticMarkup } from 'react-dom/server'
import { describe, expect, it, vi } from 'vitest'
import { AppLanguageProvider } from '../lib/AppLanguageProvider'
import { ConversationTranscript } from './HomeConversation'

describe('ConversationTranscript auto free-conversation mode', () => {
  const baseRows = [
    {
      id: 'conversation-turn/cs-1/bvad-1',
      source: '你好',
      sourceLanguage: 'zh',
      startMs: 0,
      committed: true,
      translations: { zh: '你好', en: 'Hello' },
      outputAudioStarts: {},
      outputAudioEnds: {},
    },
  ]

  it('renders auto-detect status bar and panel sublabels when auto mode is active', () => {
    const html = renderToStaticMarkup(
      <AppLanguageProvider initialLanguage="zh-CN">
        <ConversationTranscript
          languages={['en', 'zh']}
          rowsByLanguage={{ en: baseRows, zh: baseRows }}
          activeSide="bottom"
          onActiveSideChange={vi.fn()}
          speakingControls
          autoMode={{
            active: true,
            turnMode: 'auto',
            detectedSide: 'bottom',
            playing: false,
          }}
        />
      </AppLanguageProvider>,
    )
    expect(html).toContain('data-testid="conversation-auto-bar"')
    expect(html).toContain('自由对话 · 自动识别中')
    expect(html).toContain('正在说 · 自动识别')
    expect(html).toContain('点按手动锁定')
  })

  it('renders manual lock state and resume-auto button', () => {
    const html = renderToStaticMarkup(
      <AppLanguageProvider initialLanguage="zh-CN">
        <ConversationTranscript
          languages={['en', 'zh']}
          rowsByLanguage={{ en: baseRows, zh: baseRows }}
          activeSide="top"
          onActiveSideChange={vi.fn()}
          speakingControls
          autoMode={{
            active: true,
            turnMode: 'manual',
            detectedSide: 'top',
            onResumeAuto: vi.fn(),
          }}
        />
      </AppLanguageProvider>,
    )
    expect(html).toContain('已手动锁定')
    expect(html).toContain('data-testid="conversation-auto-resume"')
    expect(html).toContain('恢复自动')
  })

  it('renders interruptible playback button when speaking translation in auto mode', () => {
    const html = renderToStaticMarkup(
      <AppLanguageProvider initialLanguage="en">
        <ConversationTranscript
          languages={['en', 'zh']}
          rowsByLanguage={{ en: baseRows, zh: baseRows }}
          activeSide="bottom"
          onActiveSideChange={vi.fn()}
          speakingControls
          autoMode={{
            active: true,
            turnMode: 'auto',
            detectedSide: 'bottom',
            playing: true,
            onInterruptPlayback: vi.fn(),
          }}
        />
      </AppLanguageProvider>,
    )
    expect(html).toContain('Playing translation · Click to interrupt')
    expect(html).toContain('<button type="button" class="home-conversation-auto-status home-conversation-auto-status-btn"')
  })
})
