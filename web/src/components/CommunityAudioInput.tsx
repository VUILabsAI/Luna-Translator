import { createContext, useMemo, useRef, useState, type ReactNode } from 'react'
import { useAppLanguage } from '../lib/AppLanguageProvider'
import { wavToPCM16Mono16k } from '../lib/backfillAudio'

// The audio source of the next session. An unusable file stays selected until the user picks
// another file or the microphone, so Start never falls back to the microphone by itself.
type CommunityAudioSource =
 | { kind: 'microphone' }
 | { kind: 'loading'; name: string }
 | { kind: 'file'; name: string; pcm: Int16Array }
 | { kind: 'invalid'; name: string; error: string }

// `blocked` says why Start has to wait; it is empty when the source can be used.
export const CommunityAudioContext = createContext<{pcm:Int16Array|null;fileName?:string;blocked:string;selection:number;busy:boolean;setBusy:(busy:boolean)=>void}>({pcm:null,blocked:'',selection:0,busy:false,setBusy:()=>undefined})

// Only remember a Start attempt for the audio selection that blocked it.
// Picking another file or the microphone clears the Start banner immediately,
// while keeping the reason live if the same pending read finishes as invalid.
export function useAudioStartGuard({ blocked, selection = 0 }: { blocked: string; selection?: number }) {
 const [attemptedSelection, setAttemptedSelection] = useState<number | null>(null)

 function checkStart() {
  if (!blocked) return true
  setAttemptedSelection(selection)
  return false
 }

 return { checkStart, notice: attemptedSelection === selection ? blocked : '' }
}

async function readSource(file: File): Promise<CommunityAudioSource> {
 try {
  if (file.size > 20 * 1024 * 1024) throw new Error('文件不能超过 20 MiB')
  const pcm = wavToPCM16Mono16k(new Uint8Array(await file.arrayBuffer()))
  if (!pcm.length) throw new Error('音频为空')
  return { kind: 'file', name: file.name, pcm }
 } catch (err) {
  return { kind: 'invalid', name: file.name, error: err instanceof Error && !(err instanceof DOMException) ? err.message : '无法读取音频' }
 }
}

function blockedReason(source: CommunityAudioSource, translate: (source: string) => string) {
 if (source.kind === 'loading') return `${source.name}\n${translate('正在读取，请稍候。')}`
 if (source.kind === 'invalid') return `${source.name}\n${translate(source.error)}${translate('。请重新选择 WAV 文件，或改用麦克风。')}`
 return ''
}

export function CommunityAudioProvider({children}:{children:ReactNode}){
 const [source,setSource]=useState<CommunityAudioSource>({kind:'microphone'})
 const [busy,setBusy]=useState(false)
 const selection=useRef(0)
 const pcm=source.kind==='file'?source.pcm:null
 const { translate } = useAppLanguage()
 const blocked=blockedReason(source, translate)
 const currentSelection=selection.current
 const fileName=source.kind==='file'?source.name:undefined
 const value=useMemo(()=>({pcm,fileName,blocked,selection:currentSelection,busy,setBusy}),[pcm,fileName,blocked,currentSelection,busy])
 const chooseMicrophone=()=>{selection.current+=1;setSource({kind:'microphone'})}
 const selectFile=async (file:File|undefined)=>{
  if(!file)return
  const current=++selection.current
  setSource({kind:'loading',name:file.name})
  const next=await readSource(file)
  // A later choice wins over a file that took longer to read.
  if(current===selection.current)setSource(next)
 }
 const microphone = source.kind === 'microphone'
 const action = translate(microphone ? '选择 WAV 测试音频' : '替换 WAV')
 return <CommunityAudioContext.Provider value={value}>
  {window.location.pathname==='/' && <div className="community-audio-input">
   <label htmlFor="community-source">{translate('音频输入')}</label>
   <div className="community-audio-controls">
    <div>
     <select id="community-source" disabled={busy} value={microphone?'microphone':'file'} onChange={chooseMicrophone}>
      <option value="microphone">{translate('麦克风')}</option>
      {!microphone && <option value="file">{translate('WAV 文件')}</option>}
     </select>
     <img src="/showcase/chevron-down.svg" alt="" />
    </div>
    <label>
     {action}
     <input aria-label={action} aria-describedby="community-file-info" type="file" accept=".wav,audio/wav" disabled={busy}
      onChange={e=>{
       const file=e.target.files?.[0]
       e.target.value=''
       void selectFile(file)
      }}/>
    </label>
   </div>
   <span id="community-file-info" role={microphone ? undefined : source.kind==='invalid' ? 'alert' : 'status'}>
    {microphone ? translate('未选择文件') : source.kind==='file'
     ? translate('已选择 {name}').replace('{name}', () => source.name) + '\n' + translate('已就绪。开始后按实时速度发送，不使用麦克风。')
     : blocked}
   </span>
  </div>}
  {children}
 </CommunityAudioContext.Provider>
}
