import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { HistoryAudioArchive } from '@simultrans/ui-shared/src/historyAudio'
import { useMultilingualRealtimeSession, type MultilingualRealtimeOptions } from '@simultrans/ui-shared/src/hooks/useMultilingualRealtimeSession'
import { BACKFILL_FRAME_MS, createPCMReplayRecorderFactory } from './backfillAudio'

// Exercise one mounted session. Mutable refs carry the streaming state without
// a renderer; the microphone and socket below are entirely local fixtures.
vi.mock('react', async (importOriginal) => ({
  ...await importOriginal<typeof import('react')>(),
  useEffect: (effect: import('react').EffectCallback) => effect(),
  useRef: <T,>(current: T) => ({ current }),
  useState: <T,>(initial: T | (() => T)) => [typeof initial === 'function' ? (initial as () => T)() : initial, () => undefined],
}))
vi.mock('@simultrans/ui-shared/src/audio', async (importOriginal) => ({
  ...await importOriginal<typeof import('@simultrans/ui-shared/src/audio')>(),
  createPCMStreamPlayer: async () => ({
    setMuted: vi.fn(), push: vi.fn(), close: async () => undefined,
  }),
}))

class SocketFixture {
  static OPEN = 1
  static CLOSING = 2
  static CLOSED = 3
  static current: SocketFixture
  readyState = SocketFixture.OPEN
  sent: (string | ArrayBuffer)[] = []
  onmessage?: (frame: { data: string }) => void
  onclose?: (event: { code: number; reason: string }) => void
  constructor() { SocketFixture.current = this }
  send(frame: string | ArrayBuffer) { this.sent.push(frame) }
  close() { this.readyState = 3 }
  disconnect(code: number, reason = '') {
    this.readyState = 3
    this.onclose?.({ code, reason })
  }
  receive(event: object) { this.onmessage?.({ data: JSON.stringify(event) }) }
}

const start = async (overrides: Partial<MultilingualRealtimeOptions> = {}) => {
  let record: (pcm: ArrayBuffer) => void = () => undefined
  const onSessionRecorded = vi.fn<MultilingualRealtimeOptions['onSessionRecorded']>()
  const session = useMultilingualRealtimeSession({
    provider: 'demo', model: 'demo', sourceLanguage: 'en', targetLanguages: ['es'],
    effectiveVoiceClone: false, selectedVoice: '', deepFilterNet: false, qwen3ModelIntervalMs: 1000,
    vadLoudnessMode: 'frame_rms', vadLoudnessThresholdDbfs: -40, ready: true, notReadyReason: '',
    inputDeviceId: 'default', outputDeviceId: 'default', mutedLanguages: new Set(), refreshAudioDevices() {},
    onSessionRecorded,
    recorderFactory: async (onPCM) => {
      record = onPCM
      return {
        diagnostics: {
          capturePipeline: 'audio-worklet', capturePurpose: 'websocket-input', inputProcessing: 'raw',
          echoCancellation: null, noiseSuppression: null, autoGainControl: null, voiceIsolation: null,
        },
        stop: async () => undefined,
      }
    },
    ...overrides,
  })
  expect(await session.start()).toBeTruthy()
  return { session, socket: SocketFixture.current, record, onSessionRecorded }
}

const stopFrame = JSON.stringify({ type: 'stop' })
const spokenPCM = () => new Int16Array([1234, -1234]).buffer

describe('WebSocket turn completion', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    vi.stubGlobal('window', { location: new URL('http://localhost'), setTimeout, clearTimeout, setInterval, clearInterval, addEventListener() {}, atob })
    vi.stubGlobal('WebSocket', SocketFixture)
  })
  afterEach(() => { vi.useRealTimers(); vi.unstubAllGlobals() })

  it('sends 1.2 seconds of zero PCM after captured speech and before stop', async () => {
    const { session, socket, record } = await start()
    record(spokenPCM())
    await session.stop()
    const [pcm, ...tail] = socket.sent.slice(1, -1)
    expect(pcm).toEqual(spokenPCM())
    expect(tail).toHaveLength(12)
    for (const frame of tail) expect(frame).toEqual(new ArrayBuffer(3200))
    expect(socket.sent.at(-1)).toBe(stopFrame)
  })

  it('does not send a second silent tail if pause already flushed speech', async () => {
    const { session, socket, record } = await start()
    record(spokenPCM())
    expect(await session.pause()).toBe(true)
    const beforeStop = socket.sent.slice()
    expect(beforeStop.length).toBeGreaterThan(2)
    await session.stop()
    expect(socket.sent).toEqual([...beforeStop, stopFrame])
  })

  it('omits the silent tail when capture permission is revoked', async () => {
    let revoke: () => void = () => undefined
    const { socket, record } = await start({ privacyGate: {
      ensureAuthorized: async () => true,
      captureAuthorization: () => () => true,
      subscribeInvalidated: (callback) => { revoke = callback; return () => undefined },
    } })
    record(spokenPCM())
    revoke()
    record(spokenPCM())
    expect(socket.sent.slice(1)).toEqual([spokenPCM(), stopFrame])
  })

  it('does not append silence at the server time limit', async () => {
    const { socket, record } = await start()
    record(spokenPCM())
    socket.receive({ type: 'session_ending', reason: 'session_time_limit' })
    expect(socket.sent.slice(1)).toEqual([spokenPCM(), stopFrame])
  })

  it('opens the socket only after a slow microphone prompt, so the relay pre-auth timeout cannot close it', async () => {
    const sockets: SocketFixture[] = []
    vi.stubGlobal('WebSocket', class extends SocketFixture {
      constructor() { super(); sockets.push(this) }
    })
    let record: (pcm: ArrayBuffer) => void = () => undefined
    const session = useMultilingualRealtimeSession({
      provider: 'demo', model: 'demo', sourceLanguage: 'en', targetLanguages: ['es'],
      effectiveVoiceClone: false, selectedVoice: '', deepFilterNet: false, qwen3ModelIntervalMs: 1000,
      vadLoudnessMode: 'frame_rms', vadLoudnessThresholdDbfs: -40, ready: true, notReadyReason: '',
      inputDeviceId: 'default', outputDeviceId: 'default', mutedLanguages: new Set(), refreshAudioDevices() {},
      recorderFactory: async (onPCM) => {
        record = onPCM
        // The user answers the microphone prompt after the relay's 5 s
        // pre-auth read timeout.
        await new Promise((resolve) => setTimeout(resolve, 6000))
        return {
          diagnostics: {
            capturePipeline: 'audio-worklet', capturePurpose: 'websocket-input', inputProcessing: 'raw',
            echoCancellation: null, noiseSuppression: null, autoGainControl: null, voiceIsolation: null,
          },
          stop: async () => undefined,
        }
      },
    })
    const started = session.start()
    await vi.advanceTimersByTimeAsync(5999)
    expect(sockets).toHaveLength(0)
    await vi.advanceTimersByTimeAsync(1)
    expect(await started).toBeTruthy()
    expect(sockets).toHaveLength(1)
    expect(JSON.parse(sockets[0].sent[0] as string)).toMatchObject({ type: 'start' })
    record(spokenPCM())
    expect(sockets[0].sent.slice(1)).toEqual([spokenPCM()])
  })

  it('does not start recording and releases the microphone when the socket closes while opening', async () => {
    const sockets: ConnectingSocket[] = []
    class ConnectingSocket extends SocketFixture {
      readyState = 0
      onopen?: () => void
      onerror?: () => void
      constructor() { super(); sockets.push(this) }
    }
    vi.stubGlobal('WebSocket', ConnectingSocket)
    let record: (pcm: ArrayBuffer) => void = () => undefined
    const stopRecorder = vi.fn(async () => undefined)
    const stopTrack = vi.fn()
    const session = useMultilingualRealtimeSession({
      provider: 'demo', model: 'demo', sourceLanguage: 'en', targetLanguages: ['es'],
      effectiveVoiceClone: false, selectedVoice: '', deepFilterNet: false, qwen3ModelIntervalMs: 1000,
      vadLoudnessMode: 'frame_rms', vadLoudnessThresholdDbfs: -40, ready: true, notReadyReason: '',
      inputDeviceId: 'default', outputDeviceId: 'default', mutedLanguages: new Set(), refreshAudioDevices() {},
      recorderFactory: async (onPCM) => {
        record = onPCM
        return {
          inputTrack: { stop: stopTrack } as unknown as MediaStreamTrack,
          diagnostics: {
            capturePipeline: 'audio-worklet', capturePurpose: 'websocket-input', inputProcessing: 'raw',
            echoCancellation: null, noiseSuppression: null, autoGainControl: null, voiceIsolation: null,
          },
          stop: stopRecorder,
        }
      },
    })
    const started = session.start()
    await vi.advanceTimersByTimeAsync(0)
    expect(sockets).toHaveLength(1)
    record(spokenPCM())
    sockets[0].onerror?.()
    sockets[0].disconnect(1006)
    expect(await started).toBeUndefined()
    expect(sockets[0].sent).toEqual([])
    expect(stopTrack).toHaveBeenCalled()
    expect(stopRecorder).toHaveBeenCalled()
  })

  it('keeps only the most recent minute of audio captured while the socket opens', async () => {
    const sockets: ConnectingSocket[] = []
    class ConnectingSocket extends SocketFixture {
      readyState = 0
      onopen?: () => void
      constructor() { super(); sockets.push(this) }
      open() { this.readyState = SocketFixture.OPEN; this.onopen?.() }
    }
    vi.stubGlobal('WebSocket', ConnectingSocket)
    let record: (pcm: ArrayBuffer) => void = () => undefined
    const session = useMultilingualRealtimeSession({
      provider: 'demo', model: 'demo', sourceLanguage: 'en', targetLanguages: ['es'],
      effectiveVoiceClone: false, selectedVoice: '', deepFilterNet: false, qwen3ModelIntervalMs: 1000,
      vadLoudnessMode: 'frame_rms', vadLoudnessThresholdDbfs: -40, ready: true, notReadyReason: '',
      inputDeviceId: 'default', outputDeviceId: 'default', mutedLanguages: new Set(), refreshAudioDevices() {},
      recorderFactory: async (onPCM) => {
        record = onPCM
        return {
          diagnostics: {
            capturePipeline: 'audio-worklet', capturePurpose: 'websocket-input', inputProcessing: 'raw',
            echoCancellation: null, noiseSuppression: null, autoGainControl: null, voiceIsolation: null,
          },
          stop: async () => undefined,
        }
      },
    })
    const started = session.start()
    await vi.advanceTimersByTimeAsync(0)
    // 70 one-second chunks of 16 kHz PCM16, each tagged with its index.
    for (let second = 0; second < 70; second++) record(new Int16Array(16_000).fill(second).buffer)
    sockets[0].open()
    expect(await started).toBeTruthy()
    const flushed = sockets[0].sent.slice(1) as ArrayBuffer[]
    expect(flushed).toHaveLength(60)
    expect(new Int16Array(flushed[0])[0]).toBe(10)
    expect(new Int16Array(flushed[59])[0]).toBe(69)
  })

  it('preserves partial results but fails unfinished targets when the socket closes abnormally during processing', async () => {
    const { session, socket, onSessionRecorded } = await start({ targetLanguages: ['es', 'fr'] })
    socket.receive({ type: 'translation_done', text: 'Hola', targetLanguage: 'es' })
    await session.stop()
    socket.receive({ type: 'translation_done', text: 'Bonjour', targetLanguage: 'fr' })
    socket.receive({ type: 'audio', audio: 'AQACAA==', targetLanguage: 'es' })
    socket.receive({ type: 'audio', audio: 'AQACAA==', targetLanguage: 'fr' })
    socket.receive({ type: 'state', state: 'finished', targetLanguage: 'es' })
    socket.disconnect(1006)
    await vi.advanceTimersByTimeAsync(0)
    expect(onSessionRecorded).toHaveBeenCalledOnce()
    const entry = onSessionRecorded.mock.calls[0]?.[0]
    expect(entry.outcome).toBe('error')
    const outputs = entry.multilingualOutputs || []
    expect(outputs.find(output => output.targetLanguage === 'es')).toMatchObject({
      outcome: 'completed', translationText: 'Hola',
    })
    expect(outputs.find(output => output.targetLanguage === 'fr')).toMatchObject({
      outcome: 'error', translationText: 'Bonjour', errorCategory: 'service_error',
    })
    expect(outputs.find(output => output.targetLanguage === 'fr')?.errorReason).toBeTruthy()
  })

  it('waits for final audio and the terminal session event after text completes', async () => {
    const { session, socket, onSessionRecorded } = await start()
    await session.stop()
    socket.receive({ type: 'translation_done', text: 'Última frase.', targetLanguage: 'es' })
    socket.receive({ type: 'translation_complete', targetLanguage: 'es' })
    expect(socket.readyState).toBe(SocketFixture.OPEN)
    expect(onSessionRecorded).not.toHaveBeenCalled()
    socket.receive({ type: 'audio', audio: 'AQACAA==', targetLanguage: 'es' })
    socket.receive({ type: 'state', state: 'finished', targetLanguage: 'es' })
    await vi.advanceTimersByTimeAsync(0)
    expect(socket.readyState).toBe(3)
    expect(onSessionRecorded).toHaveBeenCalledOnce()
    const archive: HistoryAudioArchive | undefined = onSessionRecorded.mock.calls[0]?.[1]
    expect(archive?.outputs?.es?.size).toBe(48)
  })

  it('preserves WAV replay cursor across pause and resume and resets on a new session', async () => {
    const pcm = new Int16Array(320 * 4)
    for (let frame = 0; frame < 4; frame += 1) pcm.fill((frame + 1) * 101, frame * 320, (frame + 1) * 320)
    const onDone = vi.fn()
    const replayFactory = createPCMReplayRecorderFactory({ pcm, paceFactor: 1, onDone })
    const sentMarkers = (socket: SocketFixture) => socket.sent
      .filter((frame): frame is ArrayBuffer => frame instanceof ArrayBuffer && frame.byteLength === 640)
      .map((frame) => new Int16Array(frame)[0])

    const { session, socket } = await start({ recorderFactory: replayFactory })
    vi.advanceTimersByTime(BACKFILL_FRAME_MS * 2)
    expect(sentMarkers(socket)).toEqual([101, 202])

    expect(await session.pause()).toBe(true)
    vi.advanceTimersByTime(BACKFILL_FRAME_MS * 5)
    expect(sentMarkers(socket)).toEqual([101, 202])

    expect(await session.resume()).toBe(true)
    vi.advanceTimersByTime(BACKFILL_FRAME_MS * 3)
    expect(sentMarkers(socket)).toEqual([101, 202, 303, 404])
    expect(onDone).toHaveBeenCalledTimes(1)

    await session.stop()
    socket.receive({ type: 'state', state: 'finished', targetLanguage: 'es' })
    await vi.advanceTimersByTimeAsync(0)

    expect(await session.start()).toBeTruthy()
    const nextSocket = SocketFixture.current
    vi.advanceTimersByTime(BACKFILL_FRAME_MS * 2)
    expect(sentMarkers(nextSocket)).toEqual([101, 202])
    await session.stop()
  })

  it('replaces provisional text with shorter authoritative translation_done on cumulative providers', async () => {
    const { session, socket, onSessionRecorded } = await start({ provider: 'aliyun', targetLanguages: ['en'] })
    socket.receive({ type: 'translation_update', text: 'Pay fifteen tomorrow', targetLanguage: 'en' })
    socket.receive({
      type: 'translation_done',
      text: 'Pay fifty',
      segmentId: 'item_1',
      segmentText: 'Pay fifty',
      targetLanguage: 'en',
    })
    await session.stop()
    socket.receive({ type: 'state', state: 'finished', targetLanguage: 'en' })
    await vi.advanceTimersByTimeAsync(0)

    expect(onSessionRecorded).toHaveBeenCalledOnce()
    const output = onSessionRecorded.mock.calls[0]?.[0].multilingualOutputs?.find(item => item.targetLanguage === 'en')
    expect(output?.translationText).toBe('Pay fifty')
    expect(output?.translationSegments?.map(seg => seg.text)).toEqual(['Pay fifty'])
  })

  it('replaces provisional text with a shorter prefix translation_done on cumulative providers', async () => {
    const { session, socket, onSessionRecorded } = await start({ provider: 'aliyun', targetLanguages: ['en'] })
    socket.receive({ type: 'translation_update', text: 'Pay fifteen tomorrow', targetLanguage: 'en' })
    socket.receive({
      type: 'translation_done',
      text: 'Pay fifteen',
      segmentId: 'item_1',
      segmentText: 'Pay fifteen',
      targetLanguage: 'en',
    })
    await session.stop()
    socket.receive({ type: 'state', state: 'finished', targetLanguage: 'en' })
    await vi.advanceTimersByTimeAsync(0)

    expect(onSessionRecorded).toHaveBeenCalledOnce()
    const output = onSessionRecorded.mock.calls[0]?.[0].multilingualOutputs?.find(item => item.targetLanguage === 'en')
    expect(output?.translationText).toBe('Pay fifteen')
    expect(output?.translationSegments?.map(seg => seg.text)).toEqual(['Pay fifteen'])
  })

  it('preserves cumulative model_output on segment-only omni translation_done while still applying contradictory corrections', async () => {
    const { session, socket, onSessionRecorded } = await start({
      provider: 'vuilabs-qwen3simul-qwen',
      targetLanguages: ['en'],
    })
    socket.receive({
      type: 'model_output',
      text: 'Good morning. Nice to meet you.',
      modelOutputAuthoritative: true,
      targetLanguage: 'en',
    })
    socket.receive({
      type: 'translation_done',
      text: 'Nice to meet you.',
      segmentId: 'tts-2',
      segmentText: 'Nice to meet you.',
      targetLanguage: 'en',
    })
    await session.stop()
    socket.receive({ type: 'state', state: 'finished', targetLanguage: 'en' })
    await vi.advanceTimersByTimeAsync(0)

    expect(onSessionRecorded).toHaveBeenCalledOnce()
    const output = onSessionRecorded.mock.calls[0]?.[0].multilingualOutputs?.find(item => item.targetLanguage === 'en')
    expect(output?.translationText).toBe('Good morning. Nice to meet you.')

    const second = await start({
      provider: 'vuilabs-qwen3simul-qwen',
      targetLanguages: ['en'],
    })
    second.socket.receive({ type: 'translation_update', text: 'Pay fifteen tomorrow', targetLanguage: 'en' })
    second.socket.receive({
      type: 'translation_done',
      text: 'Pay fifty',
      segmentId: 'tts-1',
      segmentText: 'Pay fifty',
      targetLanguage: 'en',
    })
    await second.session.stop()
    second.socket.receive({ type: 'state', state: 'finished', targetLanguage: 'en' })
    await vi.advanceTimersByTimeAsync(0)

    const secondOutput = second.onSessionRecorded.mock.calls[0]?.[0].multilingualOutputs?.find(item => item.targetLanguage === 'en')
    expect(secondOutput?.translationText).toBe('Pay fifty')
  })
})
