import { useEffect, useRef, useState, useSyncExternalStore } from 'react'
import { AI_PROCESSOR, answerAIConsent, closeAIConsentSettings, ensureAIConsent, getAIConsentSnapshot, hasAIConsent, mountAIConsentHost, revokeAIConsent, subscribeAIConsent } from '../lib/aiConsent'
import { useAppLanguage } from '../lib/AppLanguageProvider'
import { canaryDesignEnabled } from '../lib/canaryDesign'
import LocalizedText from './LocalizedText'
import '../styles/ai-consent.css'

export function AIConsentHost({ local = false }: { local?: boolean } = {}) {
  const snapshot = useSyncExternalStore(subscribeAIConsent, getAIConsentSnapshot, () => null)
  const dialog = useRef<HTMLDialogElement>(null)
  const previousFocus = useRef<HTMLElement | null>(null)
  const [withdrawalError, setWithdrawalError] = useState('')
  useEffect(() => mountAIConsentHost(local), [local])
  useEffect(() => {
    if (snapshot && dialog.current) {
      if (!dialog.current.open) { previousFocus.current = document.activeElement as HTMLElement; dialog.current.showModal() }
      dialog.current.querySelector<HTMLButtonElement>('button')?.focus()
      // Focusing a button scrolls long text away. Start at the top.
      dialog.current.scrollTop = 0
    } else if (dialog.current?.open) { dialog.current.close(); setWithdrawalError(''); if (previousFocus.current?.isConnected) previousFocus.current.focus() }
  }, [snapshot?.id])
  const allowed = hasAIConsent()
  const { translate } = useAppLanguage()
  const [beforePolicy, afterPolicy] = translate('详见{policy}。').split('{policy}')
  return <dialog ref={dialog} className="ai-consent-dialog" aria-labelledby="ai-consent-title" onCancel={event => { event.preventDefault(); closeAIConsentSettings() }}>
    <div className="ai-consent-content"><h2 id="ai-consent-title"><LocalizedText source="AI 数据授权" /></h2>
      {local ? <p><LocalizedText source="本次同传将语音、原文和译文发送到管理员配置的本机或局域网服务，用于识别、翻译及可选的语音合成。" /></p> : (
        <p>{translate('同传需要将您的语音、识别原文、目标语言，以及您配置的热词和自定义翻译提示词发送给 {processor}，用于语音识别、翻译和生成译音。').replace('{processor}', translate(AI_PROCESSOR))}</p>
      )}
      <p><LocalizedText source="处理仅用于完成本次同传；不会用于身份识别。拒绝授权仍可浏览页面和查看历史，无法发起真实 AI 同传。模拟模式的音频仅进入本机社区后端。" /></p>
      {!local && (
        <p><LocalizedText source="声音克隆涉及音色特征处理。使用 Google Gemini 且此部署未设置预设音色时，译音将复刻您的声音，同意本授权即同意这一声音复刻；如不同意，请暂不授权。其他声音克隆功能仍遵循对应模式的独立告知和选择。" /></p>
      )}
      <p><LocalizedText source="您可在「社区版设置 → AI 数据授权」撤销。撤销后正在发送的语音将立即停止，已有字幕和已接收音频会安全收尾。" /></p>
      <p>{beforePolicy}<a href="/legal/privacy-policy" target="_blank" rel="noreferrer"><LocalizedText source="《隐私政策》" /></a>{afterPolicy}</p>
      {withdrawalError && <p role="alert" className="ai-consent-error">{translate(withdrawalError)}</p>}
      <div className="ai-consent-actions">{snapshot?.kind === 'request' ? <><button type="button" onClick={() => answerAIConsent(false)}><LocalizedText source="暂不授权" /></button><button type="button" className="is-primary" onClick={() => answerAIConsent(true)}><LocalizedText source="同意并继续" /></button></> : <><button type="button" onClick={closeAIConsentSettings}><LocalizedText source="关闭窗口" /></button>{allowed || withdrawalError ? <button type="button" className="is-primary" onClick={() => { if (!revokeAIConsent()) setWithdrawalError('本页面已停止发送，但撤销未保存。请在其他页面停止发送，检查浏览器存储后重试。') }}><LocalizedText source={withdrawalError ? '重试撤销' : '撤销授权'} /></button> : <button type="button" className="is-primary" onClick={() => { closeAIConsentSettings(); void ensureAIConsent() }}><LocalizedText source="前往授权" /></button>}</>}</div>
    </div>
  </dialog>
}
