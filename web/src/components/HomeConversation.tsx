import { useEffect, useRef, useState } from 'react'
import type { MultilingualShowcaseRow } from '../lib/multilingualShowcase'
import { useAppLanguage } from '../lib/AppLanguageProvider'
import '../styles/home-conversation.css'
import type { TranscriptDisplayMode } from '../lib/transcriptDisplay'

export type ConversationSide = 'top' | 'bottom'
export type ConversationLanguages = [string, string]

const languages = [
  { code: 'zh', native: '中文', name: '中文', original: '原文', translated: '译文' },
  { code: 'en', native: 'English', name: '英语', original: 'Original', translated: 'Translated' },
] as const

function languageLabel(code: string) {
  return languages.find(language => language.code === code)
    ?? { code, native: code, name: code, original: '原文', translated: '译文' }
}

export function ConversationLanguageControls({
  languages: selected,
  disabled = false,
  onChange,
}: {
  languages: ConversationLanguages
  disabled?: boolean
  onChange: (languages: ConversationLanguages) => void
}) {
  const { translate } = useAppLanguage()
  const choose = (index: 0 | 1, code: string) => {
    if (disabled || !languages.some(language => language.code === code) || code === selected[index === 0 ? 1 : 0]) return
    onChange(index === 0 ? [code, selected[1]] : [selected[0], code])
  }

  return (
    <fieldset className="home-conversation-languages" disabled={disabled}>
      <legend>{translate('面对面，选择两种语言')}</legend>
      <div className="home-conversation-language-pair">
        {([0, 1] as const).map((index) => (
          <label key={index} className="home-conversation-language-choice">
            <span>{translate(index === 0 ? '上方语言' : '下方语言')}</span>
            <select
              aria-label={translate(index === 0 ? '上方语言' : '下方语言')}
              value={selected[index]}
              onChange={event => choose(index, event.target.value)}
            >
              {languages.map(language => (
                <option
                  key={language.code}
                  value={language.code}
                  disabled={language.code === selected[index === 0 ? 1 : 0]}
                >
                  {translate(language.native)}
                </option>
              ))}
            </select>
          </label>
        ))}
        <button
          type="button"
          className="home-conversation-swap"
          aria-label={translate('交换上下语言')}
          onClick={() => { if (!disabled) onChange([selected[1], selected[0]]) }}
        >
          <span aria-hidden="true">⇄</span>
        </button>
      </div>
      <p>{translate('共用一支麦克风，轮流说话；录音前可更换语言。')}</p>
    </fieldset>
  )
}

export type HomeConversationAutoMode = {
  active: boolean
  turnMode: 'auto' | 'manual'
  detectedSide: 'top' | 'bottom' | 'other' | null
  playing?: boolean
  onResumeAuto?: () => void
  onInterruptPlayback?: () => void
}

export function ConversationTranscript({
  languages: selected,
  rowsByLanguage,
  activeSide,
  onActiveSideChange,
  displayModes,
  speakingControls = false,
  disabled = false,
  autoMode,
}: {
  languages: ConversationLanguages
  rowsByLanguage: Record<string, MultilingualShowcaseRow[]>
  activeSide: ConversationSide
  onActiveSideChange: (side: ConversationSide) => void
  displayModes?: Record<ConversationSide, TranscriptDisplayMode>
  speakingControls?: boolean
  disabled?: boolean
  autoMode?: HomeConversationAutoMode
}) {
  const { translate } = useAppLanguage()
  const autoActive = Boolean(autoMode?.active)
  const autoManualLocked = autoActive && autoMode?.turnMode === 'manual'
  const autoStatusText = !autoActive
    ? ''
    : autoManualLocked
      ? translate('已手动锁定')
      : autoMode?.playing
        ? translate('正在播报译音 · 点按可打断')
        : autoMode?.detectedSide === 'other'
          ? translate('检测到其他语言 · 双向翻译中')
          : autoMode?.detectedSide === 'top' || autoMode?.detectedSide === 'bottom'
            ? translate('自由对话 · 自动识别中')
            : translate('自由对话 · 直接开口说话')
  return (
    <div className={`home-conversation-transcript${autoStatusText ? ' has-auto-bar' : ''}`} aria-label={translate('双语对话字幕')}>
      {autoStatusText && (
        <div className="home-conversation-auto-bar" role="status" data-testid="conversation-auto-bar">
          {autoMode?.playing && !autoManualLocked && autoMode.onInterruptPlayback ? (
            <button type="button" className="home-conversation-auto-status home-conversation-auto-status-btn" data-testid="conversation-auto-status" onClick={autoMode.onInterruptPlayback}>
              {autoStatusText}
            </button>
          ) : (
            <span className="home-conversation-auto-status" data-testid="conversation-auto-status">{autoStatusText}</span>
          )}
          {autoManualLocked && autoMode?.onResumeAuto && (
            <button type="button" className="home-conversation-auto-resume" data-testid="conversation-auto-resume" onClick={autoMode.onResumeAuto}>
              {translate('恢复自动')}
            </button>
          )}
        </div>
      )}
      {(['top', 'bottom'] as const).map((side, index) => {
        const panelActive = autoActive && autoMode?.turnMode === 'auto'
          ? autoMode.detectedSide === side
          : activeSide === side
        const sublabel = autoActive
          ? (autoMode?.turnMode === 'auto'
            ? (panelActive ? translate('正在说 · 自动识别') : translate('点按手动锁定'))
            : (panelActive ? translate('已手动锁定') : translate('点按手动锁定')))
          : undefined
        return (
          <ConversationPanel
            key={side}
            side={side}
            language={selected[index]}
            rows={rowsByLanguage[selected[index]] ?? []}
            active={panelActive}
            sublabel={sublabel}
            onActivate={() => onActiveSideChange(side)}
            displayMode={displayModes?.[side]}
            speakingControls={speakingControls}
            disabled={disabled}
          />
        )
      })}
    </div>
  )
}

function ConversationPanel({ side, language, rows, active, sublabel, onActivate, displayMode = 'bilingual', speakingControls = false, disabled = false }: {
  side: ConversationSide
  language: string
  rows: MultilingualShowcaseRow[]
  active: boolean
  sublabel?: string
  onActivate: () => void
  displayMode?: TranscriptDisplayMode
  speakingControls?: boolean
  disabled?: boolean
}) {
  const { language: appLanguage, translate } = useAppLanguage()
  const [rotated, setRotated] = useState(side === 'top')
  const scrollRef = useRef<HTMLDivElement>(null)
  const followRef = useRef(true)
  const label = languageLabel(language)
  const originalLabel = appLanguage === 'zh-CN' ? label.original : translate('原文')
  const translatedLabel = appLanguage === 'zh-CN' ? label.translated : translate('译文')
  const named = (text: string) => translate(text).replace('{language}', () => translate(label.name))
  const visibleRows = rows.filter(row => row.source.trim() || row.translations[language]?.trim())

  // Retain every supplied row and follow new text only while the reader is at
  // the end. Browsing older captions must not be interrupted by live updates.
  useEffect(() => {
    const scroller = scrollRef.current
    if (scroller && followRef.current) scroller.scrollTop = scroller.scrollHeight
  }, [rows, language])

  return (
    <section
      className={`home-conversation-panel${active ? ' is-active' : ''}`}
      aria-label={named(side === 'top' ? '上方{language}字幕' : '下方{language}字幕')}
      data-side={side}
    >
      <div className={`home-conversation-panel-content${rotated ? ' is-rotated' : ''}`}>
        <header className="home-conversation-panel-header">
          <button type="button" onClick={onActivate} disabled={disabled} aria-pressed={active} aria-label={speakingControls ? translate(side === 'top' ? '切换到上方屏幕发言' : '切换到下方屏幕发言') : named('选择{language}语言提示')}>
            <span lang={language}>{label.native}</span>
            <small>{sublabel ?? translate(speakingControls ? active ? '当前发言方' : '点击切换发言' : active ? '当前语言提示' : '点击选择语言提示')}</small>
          </button>
        </header>
        <div
          className="home-conversation-panel-scroll"
          ref={scrollRef}
          tabIndex={0}
          aria-label={named('{language}字幕记录')}
          onScroll={(event) => {
            const target = event.currentTarget
            followRef.current = target.scrollHeight - target.scrollTop - target.clientHeight < 32
          }}
        >
          {visibleRows.length === 0 ? (
            <p className="home-conversation-empty">{translate('开始说话，字幕会显示在这里。')}</p>
          ) : visibleRows.map((row, index) => {
            const translation = row.translations[language]?.trim() ?? ''
            const source = row.source.trim()
            const sameText = Boolean(source && source === translation)
            return (
              <article key={row.id} className={`home-conversation-row${index === visibleRows.length - 1 ? ' is-latest' : ''}`}>
                {displayMode !== 'translation' && source && !sameText && (
                  <p className="home-conversation-original" lang={row.sourceLanguage}><span>{originalLabel}</span>{row.source}</p>
                )}
                {displayMode !== 'source' && (translation || sameText) ? (
                  <p className="home-conversation-translation" lang={language}>
                    <span>{sameText ? originalLabel : translatedLabel}</span>
                    {sameText ? row.source : row.translations[language]}
                  </p>
                ) : displayMode !== 'source' ? (
                  <p className="home-conversation-pending">{translate('等待')}{translate(label.name)}{translate('译文…')}</p>
                ) : null}
                {displayMode === 'source' && sameText && <p className="home-conversation-original" lang={row.sourceLanguage}>{source}</p>}
              </article>
            )
          })}
        </div>
      </div>
      <button
        type="button"
        className="home-conversation-rotate"
        aria-label={translate(side === 'top' ? '翻转上方字幕方向' : '翻转下方字幕方向')}
        aria-pressed={rotated}
        onClick={() => setRotated(current => !current)}
      >
        <span aria-hidden="true">↻</span><span>{translate('转向')}</span>
      </button>
    </section>
  )
}
