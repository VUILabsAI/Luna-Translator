import { renderToStaticMarkup } from 'react-dom/server'
import { describe, expect, it, vi } from 'vitest'
import { AppLanguageProvider } from '../lib/AppLanguageProvider'
import { conversationDeviceOptions } from '../lib/conversationAudio'
import { translateUiLabel, type AppLanguage } from '../lib/i18n'
import { TRANSCRIPT_DISPLAY_OPTIONS } from '../lib/transcriptDisplay'
import {
  DeviceCombobox,
  LocalAudioMonitorSettings,
  noisePresetOptions,
  noiseReductionOptions,
  showcaseTTSOptions,
} from './MultilingualShowcasePage'

const languages: AppLanguage[] = ['en', 'de', 'id', 'tr']
const chinese = /\p{Script=Han}/u

const combobox = (label: string, language: AppLanguage) => renderToStaticMarkup(
  <AppLanguageProvider initialLanguage={language}>
    <DeviceCombobox ariaLabel="选择输入设备" options={[{ value: 'a', label }]} value="a" disabled={false} onChange={vi.fn()} />
  </AppLanguageProvider>,
)

describe('settings menu translation', () => {
  it('shows the selected choice in the app language', () => {
    expect(combobox('耳机收声', 'en')).toContain('>Headset microphone<')
    expect(combobox('耳机收声', 'de')).toContain('>Headset-Mikrofon<')
    expect(combobox('耳机收声', 'zh-CN')).toContain('>耳机收声<')
  })

  it('keeps the name of a device as the browser gives it', () => {
    expect(combobox('会议室麦克风 USB', 'en')).toContain('>会议室麦克风 USB<')
  })

  it.each(languages)('has every fixed choice in %s', (language) => {
    const options = [
      ...noiseReductionOptions('frame_rms'),
      ...noiseReductionOptions('p90_400ms'),
      ...noisePresetOptions('custom'),
      ...noisePresetOptions('phone-call'),
      ...noisePresetOptions('headphones', true),
      ...noisePresetOptions('headphones', false, true),
      ...showcaseTTSOptions([], 'pro'),
      ...TRANSCRIPT_DISPLAY_OPTIONS,
      ...conversationDeviceOptions([], 'gone', 'input'),
      ...conversationDeviceOptions([], 'gone', 'output'),
    ]
    expect(options.map(({ label }) => translateUiLabel(label, language)).filter((label) => chinese.test(label))).toEqual([])
  })

  it.each(languages)('has no Chinese in the local monitoring settings in %s', (language) => {
    const html = renderToStaticMarkup(
      <AppLanguageProvider initialLanguage={language}>
        <LocalAudioMonitorSettings options={[{ value: 'auto', label: '自动（耳机）' }]} choice="auto" deviceId="a" volume={0.5} disabled={false} notice="" onDeviceChange={vi.fn()} onVolumeChange={vi.fn()} />
      </AppLanguageProvider>,
    )
    expect(html).not.toMatch(chinese)
  })
})
