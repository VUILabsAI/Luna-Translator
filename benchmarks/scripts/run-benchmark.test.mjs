import assert from 'node:assert/strict'
import test from 'node:test'
import {
  CHUNK_BYTES,
  computeHotwordHitRate,
  detectSpeechOnsetMs,
  parseMetricXJsonl,
  parsePcm16Wav,
  parseXCometJson,
  pcm16Rms,
  percentile,
  renderMarkdownReport,
} from './benchmark-lib.mjs'

function makeWav(pcmSamples, sampleRate = 16_000, channels = 1, bitsPerSample = 16) {
  const dataLen = pcmSamples.length * 2
  const buf = Buffer.alloc(44 + dataLen)
  buf.write('RIFF', 0)
  buf.writeUInt32LE(36 + dataLen, 4)
  buf.write('WAVE', 8)
  buf.write('fmt ', 12)
  buf.writeUInt32LE(16, 16)
  buf.writeUInt16LE(1, 20)
  buf.writeUInt16LE(channels, 22)
  buf.writeUInt32LE(sampleRate, 24)
  buf.writeUInt32LE(sampleRate * channels * (bitsPerSample / 8), 28)
  buf.writeUInt16LE(channels * (bitsPerSample / 8), 32)
  buf.writeUInt16LE(bitsPerSample, 34)
  buf.write('data', 36)
  buf.writeUInt32LE(dataLen, 40)
  for (let i = 0; i < pcmSamples.length; i += 1) {
    buf.writeInt16LE(pcmSamples[i], 44 + i * 2)
  }
  return buf
}

test('parsePcm16Wav validates 16kHz mono PCM16 and rejects invalid rates', () => {
  const wav = makeWav(new Int16Array(16_000))
  const parsed = parsePcm16Wav(wav)
  assert.equal(parsed.sampleRate, 16_000)
  assert.equal(parsed.channels, 1)
  assert.equal(parsed.durationSec, 1)
  assert.equal(parsed.pcmBytes.byteLength, 32_000)

  assert.throws(() => parsePcm16Wav(makeWav(new Int16Array(160), 44_100)), /Expected 16000 Hz/)
  assert.throws(() => parsePcm16Wav(Buffer.from('not a wav')), /too short/)
})

test('detectSpeechOnsetMs skips leading silence frames and finds speech onset', () => {
  // 2 silent 100ms chunks (3200 samples), then loud speech on chunk index 2 (200ms).
  const samples = new Int16Array(4_800)
  for (let i = 3_200; i < 4_800; i += 1) samples[i] = 4_000
  const bytes = new Uint8Array(samples.buffer)
  assert.equal(bytes.byteLength, CHUNK_BYTES * 3)
  assert.equal(pcm16Rms(bytes.subarray(0, CHUNK_BYTES)), 0)
  assert.equal(detectSpeechOnsetMs(bytes), 200)
})

test('percentile and hotword hit rate calculate accurately', () => {
  assert.equal(percentile([100, 200, 300, 400, 500], 50), 300)
  assert.equal(percentile([100, 200, 300, 400, 500], 90), 500)
  assert.equal(percentile([null, undefined], 50), null)

  const rate = computeHotwordHitRate([
    { hypothesis: 'We discussed West Lake and Luna Translator.', hotwords: [{ target: 'West Lake' }, { target: 'Hangzhou' }] },
    { hypothesis: 'Simultaneous interpretation latency.', hotwords: [{ target: 'simultaneous interpretation' }] },
  ])
  assert.equal(rate, 66.7)
})

test('parseXCometJson and parseMetricXJsonl parse official scorer outputs', () => {
  const xc = parseXCometJson(JSON.stringify({
    system_score: 0.91234,
    segments: [
      { score: 0.95, errors: [] },
      { score: 0.87, errors: [{ text: 'foo', severity: 'minor' }] },
    ],
  }))
  assert.deepEqual(xc, { systemScore: 0.9123, segmentCount: 2, errorSpans: 1 })

  const mx = parseMetricXJsonl([
    JSON.stringify({ provider: 'luna', prediction: 1.2 }),
    JSON.stringify({ provider: 'luna', prediction: 1.8 }),
    JSON.stringify({ provider: 'openai', prediction: 2.5 }),
  ].join('\n'))
  assert.equal(mx.count, 3)
  assert.equal(mx.perProvider.luna.mean, 1.5)
  assert.equal(mx.perProvider.openai.mean, 2.5)
})

test('renderMarkdownReport outputs leaderboard table with xCOMET & MetricX-24 columns', () => {
  const md = renderMarkdownReport(
    {
      generatedAtUtc: '2026-12-12T00:00:00Z',
      track: 'fleurs',
      region: 'singapore',
      pace: 1,
      sourceLanguage: 'zh',
      targetLanguage: 'en',
      buildSha: 'abc1234',
      clipCount: 50,
      scorers: ['Unbabel/XCOMET-XL', 'google/metricx-24-hybrid-xl-v2p6'],
    },
    {
      providers: [{
        provider: 'luna',
        model: 'LunaLT Flash v3',
        completedClips: 50,
        totalClips: 50,
        ttftP50Ms: 420,
        ttftP90Ms: 680,
        ttfaP50Ms: 790,
        ttfaP90Ms: 1120,
        xcometScore: 0.9231,
        metricx24Score: 1.42,
        hotwordHitRatePct: 96.5,
        totalOutputAudioSec: 312.5,
      }],
    },
  )
  assert.match(md, /xCOMET \(↑\)/)
  assert.match(md, /MetricX-24 \(↓\)/)
  assert.match(md, /\| \*\*luna\*\* \| `LunaLT Flash v3` \| 50\/50 \| 420 ms \/ 680 ms \| 790 ms \/ 1120 ms \| 0\.9231 \| 1\.42 \| 96\.5% \| 312\.50 s \|/)
  assert.match(md, /comet-score -s xcomet\/luna\/src\.txt/)
  assert.match(md, /python -m metricx24\.predict/)
})
