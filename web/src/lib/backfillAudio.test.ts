import { describe, expect, it, vi } from 'vitest'
import { BACKFILL_FRAME_MS, createPCMReplayRecorderFactory, wavToPCM16Mono16k } from './backfillAudio'
import { slicePlaybackWav } from './playbackWav'

function wav(samples: Int16Array, sampleRate = 16_000, channels = 1, format = 1, bitsPerSample = 16): Uint8Array {
  const dataBytes = samples.length * 2
  const buffer = new ArrayBuffer(44 + dataBytes)
  const view = new DataView(buffer)
  const write = (offset: number, text: string) => { for (let i = 0; i < text.length; i += 1) view.setUint8(offset + i, text.charCodeAt(i)) }
  write(0, 'RIFF'); view.setUint32(4, 36 + dataBytes, true); write(8, 'WAVE')
  write(12, 'fmt '); view.setUint32(16, 16, true); view.setUint16(20, format, true); view.setUint16(22, channels, true)
  view.setUint32(24, sampleRate, true); view.setUint32(28, sampleRate * channels * 2, true); view.setUint16(32, channels * 2, true); view.setUint16(34, bitsPerSample, true)
  write(36, 'data'); view.setUint32(40, dataBytes, true)
  samples.forEach((sample, index) => view.setInt16(44 + index * 2, sample, true))
  return new Uint8Array(buffer)
}

function wavFromChunks(chunks: Array<{ id: string; body: Uint8Array }>): Uint8Array {
  let total = 12
  for (const chunk of chunks) total += 8 + chunk.body.byteLength + (chunk.body.byteLength % 2)
  const out = new Uint8Array(total)
  const view = new DataView(out.buffer)
  const write = (offset: number, text: string) => { for (let i = 0; i < text.length; i += 1) out[offset + i] = text.charCodeAt(i) }
  write(0, 'RIFF'); view.setUint32(4, total - 8, true); write(8, 'WAVE')
  let offset = 12
  for (const chunk of chunks) {
    write(offset, chunk.id)
    view.setUint32(offset + 4, chunk.body.byteLength, true)
    out.set(chunk.body, offset + 8)
    offset += 8 + chunk.body.byteLength + (chunk.body.byteLength % 2)
  }
  return out
}

function fmtChunk(sampleRate = 16_000, channels = 1, format = 1, bitsPerSample = 16): Uint8Array {
  const body = new Uint8Array(16)
  const view = new DataView(body.buffer)
  view.setUint16(0, format, true)
  view.setUint16(2, channels, true)
  view.setUint32(4, sampleRate, true)
  view.setUint32(8, sampleRate * channels * 2, true)
  view.setUint16(12, channels * 2, true)
  view.setUint16(14, bitsPerSample, true)
  return body
}

function pcmChunk(samples: Int16Array): Uint8Array {
  const body = new Uint8Array(samples.length * 2)
  const view = new DataView(body.buffer)
  samples.forEach((sample, index) => view.setInt16(index * 2, sample, true))
  return body
}

describe('wavToPCM16Mono16k', () => {
  it('16k 单声道原样返回', () => {
    const samples = new Int16Array([1, -2, 3, -4])
    expect(Array.from(wavToPCM16Mono16k(wav(samples)))).toEqual([1, -2, 3, -4])
  })

  it('双声道取平均，8k 重采样到 16k', () => {
    const stereo = wavToPCM16Mono16k(wav(new Int16Array([10, 20, 30, 50]), 16_000, 2))
    expect(Array.from(stereo)).toEqual([15, 40])
    const up = wavToPCM16Mono16k(wav(new Int16Array([0, 100]), 8_000))
    expect(up.length).toBe(4)
    expect(up[0]).toBe(0)
    expect(up[1]).toBe(50)
  })

  it('非 WAV 报错', () => {
    expect(() => wavToPCM16Mono16k(new Uint8Array([1, 2, 3]))).toThrow('不是 WAV 文件')
  })

  it('rejects WAV missing a fmt chunk or with a short/truncated fmt chunk', () => {
    const noFmt = wavFromChunks([{ id: 'data', body: pcmChunk(new Int16Array([1, 2])) }])
    expect(() => wavToPCM16Mono16k(noFmt)).toThrow('WAV 缺少 fmt 块')

    const shortFmt = wavFromChunks([
      { id: 'fmt ', body: fmtChunk().subarray(0, 14) },
      { id: 'data', body: pcmChunk(new Int16Array([1, 2])) },
    ])
    expect(() => wavToPCM16Mono16k(shortFmt)).toThrow('WAV fmt 块不完整')

    const truncatedFmt = wav(new Int16Array([1, 2])).subarray(0, 30)
    expect(() => wavToPCM16Mono16k(truncatedFmt)).toThrow('WAV fmt 块不完整')

    const extendedFmtBody = new Uint8Array(18)
    extendedFmtBody.set(fmtChunk(16_000, 1))
    const extendedFmt = wavFromChunks([
      { id: 'fmt ', body: extendedFmtBody },
      { id: 'data', body: pcmChunk(new Int16Array([5, -5])) },
    ])
    expect(Array.from(wavToPCM16Mono16k(extendedFmt))).toEqual([5, -5])
  })

  it('rejects out-of-range channel counts and sample rates', () => {
    const samples = new Int16Array([1, 2, 3, 4])
    expect(() => wavToPCM16Mono16k(wav(samples, 16_000, 0))).toThrow('不支持的 WAV 声道数')
    expect(() => wavToPCM16Mono16k(wav(samples, 16_000, 9))).toThrow('不支持的 WAV 声道数')

    expect(() => wavToPCM16Mono16k(wav(samples, 0, 1))).toThrow('不支持的 WAV 采样率')
    expect(() => wavToPCM16Mono16k(wav(new Int16Array(256_000), 1, 1))).toThrow('不支持的 WAV 采样率')
    expect(() => wavToPCM16Mono16k(wav(samples, 7_999, 1))).toThrow('不支持的 WAV 采样率')
    expect(() => wavToPCM16Mono16k(wav(samples, 192_001, 1))).toThrow('不支持的 WAV 采样率')

    const eightChannels = new Int16Array([8, 8, 8, 8, 8, 8, 8, 8])
    expect(Array.from(wavToPCM16Mono16k(wav(eightChannels, 16_000, 8)))).toEqual([8])
    expect(wavToPCM16Mono16k(wav(new Int16Array(24), 192_000, 1)).length).toBe(2)
  })

  it('scans both data and fmt chunks even when data precedes fmt', () => {
    const dataFirst = wavFromChunks([
      { id: 'data', body: pcmChunk(new Int16Array([10, 20, 30, 50])) },
      { id: 'fmt ', body: fmtChunk(8_000, 2) },
    ])
    expect(Array.from(wavToPCM16Mono16k(dataFirst))).toEqual([15, 28, 40, 40])

    const oddDataFirst = wavFromChunks([
      { id: 'data', body: new Uint8Array([10, 0, 20, 0, 99]) },
      { id: 'fmt ', body: fmtChunk(16_000, 1) },
    ])
    expect(Array.from(wavToPCM16Mono16k(oddDataFirst))).toEqual([10, 20])

    const nonPcmDataFirst = wavFromChunks([
      { id: 'data', body: pcmChunk(new Int16Array([10, 20])) },
      { id: 'fmt ', body: fmtChunk(16_000, 1, 3, 32) },
    ])
    expect(() => wavToPCM16Mono16k(nonPcmDataFirst)).toThrow('只支持 16-bit PCM WAV')
  })

  it('returns empty PCM when data chunk has zero samples at non-16k sample rates', () => {
    expect(wavToPCM16Mono16k(wav(new Int16Array(0), 48_000, 1)).length).toBe(0)
  })
})

describe('slicePlaybackWav', () => {
  it('skips padded chunks and clips PCM without reading the whole WAV', async () => {
    const canonical = wav(new Int16Array([10, 20, 30, 40]), 1000)
    const metadata = new Uint8Array([74, 85, 78, 75, 3, 0, 0, 0, 1, 2, 3, 0]) // JUNK
    const riff = canonical.slice(0, 12)
    new DataView(riff.buffer).setUint32(4, canonical.byteLength + metadata.byteLength - 8, true)
    const recording = new Blob([riff, metadata, canonical.slice(12)])
    const readWholeFile = vi.spyOn(recording, 'arrayBuffer').mockRejectedValue(new Error('whole-track read'))

    const clip = await slicePlaybackWav(recording, 1, 3)
    const pcm = new DataView(await clip.arrayBuffer())

    expect(readWholeFile).not.toHaveBeenCalled()
    expect(clip.type).toBe('audio/wav')
    expect(pcm.byteLength).toBe(48)
    expect(pcm.getUint32(40, true)).toBe(4)
    expect([pcm.getInt16(44, true), pcm.getInt16(46, true)]).toEqual([20, 30])
  })

  it('rejects a truncated PCM chunk', async () => {
    const truncated = wav(new Int16Array([10, 20])).slice(0, -1)
    await expect(slicePlaybackWav(new Blob([truncated]), 0)).rejects.toThrow('回放音频不完整')
  })
})

describe('createPCMReplayRecorderFactory', () => {
  it('按 20ms 一块、2× 节奏推送，发完回调 onDone，stop 后不再推送', async () => {
    vi.useFakeTimers()
    try {
      const pcm = new Int16Array(320 * 3 + 100) // 3 整块 + 1 尾块
      pcm.fill(7)
      const frames: number[] = []
      const progress: number[] = []
      const onDone = vi.fn()
      const factory = createPCMReplayRecorderFactory({ pcm, paceFactor: 2, onProgress: (f) => progress.push(f), onDone })
      const handle = await factory((buffer) => frames.push(buffer.byteLength))
      expect(frames).toEqual([])
      vi.advanceTimersByTime(BACKFILL_FRAME_MS / 2)
      expect(frames).toEqual([640])
      vi.advanceTimersByTime(BACKFILL_FRAME_MS / 2 * 3)
      expect(frames).toEqual([640, 640, 640, 200])
      expect(onDone).not.toHaveBeenCalled()
      vi.advanceTimersByTime(BACKFILL_FRAME_MS / 2)
      expect(onDone).toHaveBeenCalledTimes(1)
      expect(progress[progress.length - 1]).toBe(1)
      await handle.stop()
      vi.advanceTimersByTime(1000)
      expect(frames).toHaveLength(4)
    } finally {
      vi.useRealTimers()
    }
  })

  it('stop 后不再推送也不回调 onDone', async () => {
    vi.useFakeTimers()
    try {
      const onDone = vi.fn()
      const factory = createPCMReplayRecorderFactory({ pcm: new Int16Array(320 * 10), paceFactor: 1, onDone })
      const frames: number[] = []
      const handle = await factory((buffer) => frames.push(buffer.byteLength))
      vi.advanceTimersByTime(BACKFILL_FRAME_MS * 2)
      expect(frames).toHaveLength(2)
      await handle.stop()
      vi.advanceTimersByTime(BACKFILL_FRAME_MS * 20)
      expect(frames).toHaveLength(2)
      expect(onDone).not.toHaveBeenCalled()
    } finally {
      vi.useRealTimers()
    }
  })

  it('preserves replay cursor across pause and resume cycles until EOF', async () => {
    vi.useFakeTimers()
    try {
      const pcm = new Int16Array(320 * 4)
      for (let frame = 0; frame < 4; frame += 1) pcm.fill((frame + 1) * 100, frame * 320, (frame + 1) * 320)
      const received: number[] = []
      const progress: number[] = []
      const onDone = vi.fn()
      const factory = createPCMReplayRecorderFactory({
        pcm,
        paceFactor: 1,
        onProgress: (fraction) => progress.push(fraction),
        onDone,
      })
      const collect = (buffer: ArrayBuffer) => received.push(new Int16Array(buffer)[0])

      const first = await factory(collect)
      vi.advanceTimersByTime(BACKFILL_FRAME_MS)
      expect(received).toEqual([100])
      await first.stop()

      const resumed = await factory(collect, { resume: true })
      vi.advanceTimersByTime(BACKFILL_FRAME_MS * 2)
      expect(received).toEqual([100, 200, 300])
      expect(onDone).not.toHaveBeenCalled()
      await resumed.stop()

      const resumedAgain = await factory(collect, { resume: true })
      vi.advanceTimersByTime(BACKFILL_FRAME_MS * 2)
      expect(received).toEqual([100, 200, 300, 400])
      expect(onDone).toHaveBeenCalledTimes(1)
      expect(progress).toEqual([0.25, 0.5, 0.75, 1, 1])
      await resumedAgain.stop()
    } finally {
      vi.useRealTimers()
    }
  })

  it('resets replay cursor to 0 on a new session', async () => {
    vi.useFakeTimers()
    try {
      const pcm = new Int16Array(320 * 3)
      for (let frame = 0; frame < 3; frame += 1) pcm.fill((frame + 1) * 11, frame * 320, (frame + 1) * 320)
      const onDone = vi.fn()
      const factory = createPCMReplayRecorderFactory({ pcm, paceFactor: 1, onDone })

      const firstReceived: number[] = []
      const first = await factory((buffer) => firstReceived.push(new Int16Array(buffer)[0]))
      vi.advanceTimersByTime(BACKFILL_FRAME_MS * 2)
      expect(firstReceived).toEqual([11, 22])
      await first.stop()

      const secondReceived: number[] = []
      const second = await factory((buffer) => secondReceived.push(new Int16Array(buffer)[0]))
      vi.advanceTimersByTime(BACKFILL_FRAME_MS * 4)
      expect(secondReceived).toEqual([11, 22, 33])
      expect(onDone).toHaveBeenCalledTimes(1)
      await second.stop()

      const thirdReceived: number[] = []
      const third = await factory((buffer) => thirdReceived.push(new Int16Array(buffer)[0]), { resume: false })
      vi.advanceTimersByTime(BACKFILL_FRAME_MS)
      expect(thirdReceived).toEqual([11])
      await third.stop()
    } finally {
      vi.useRealTimers()
    }
  })

  it('finishes without replaying when resumed after the final frame was already sent', async () => {
    vi.useFakeTimers()
    try {
      const pcm = new Int16Array(320 * 2)
      pcm.fill(5, 0, 320)
      pcm.fill(6, 320, 640)
      const received: number[] = []
      const onDone = vi.fn()
      const factory = createPCMReplayRecorderFactory({ pcm, paceFactor: 1, onDone })
      const collect = (buffer: ArrayBuffer) => received.push(new Int16Array(buffer)[0])

      const first = await factory(collect)
      vi.advanceTimersByTime(BACKFILL_FRAME_MS * 2)
      expect(received).toEqual([5, 6])
      expect(onDone).not.toHaveBeenCalled()
      await first.stop()

      const resumed = await factory(collect, { resume: true })
      vi.advanceTimersByTime(BACKFILL_FRAME_MS)
      expect(received).toEqual([5, 6])
      expect(onDone).toHaveBeenCalledTimes(1)
      await resumed.stop()
    } finally {
      vi.useRealTimers()
    }
  })
})
