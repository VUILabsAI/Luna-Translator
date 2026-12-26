import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import test from 'node:test'
import {
  CHUNK_BYTES,
  computeHotwordHitRate,
  detectSpeechOnsetMs,
  effectiveOnsetMs,
  mergeScoresIntoSummary,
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
  assert.deepEqual(xc, { systemScore: 0.9123, segmentCount: 2, entryCount: 2, errorSpans: 1 })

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

const runner = fileURLToPath(new URL('./run-benchmark.mjs', import.meta.url))

test('benchmark CLI rejects unknown and valueless options before processing clips', () => {
  for (const [args, diagnostic] of [
    [['--provider', 'luna'], /unknown option.*--provider/i],
    [['--providers'], /argument.*missing|requires a value/i],
  ]) {
    const result = spawnSync(process.execPath, [runner, '--wav', 'not-a-file.wav', ...args],
      { encoding: 'utf8', timeout: 5_000 })
    assert.equal(result.status, 1, result.stderr)
    assert.match(result.stderr, diagnostic)
  }
})

test('benchmark CLI rejects invalid --limit values and accepts a valid one', t => {
  for (const limit of ['abc', '0', '-2', '1.5', '']) {
    const result = spawnSync(process.execPath, [runner, '--wav', 'not-a-file.wav', `--limit=${limit}`],
      { encoding: 'utf8', timeout: 5_000 })
    assert.equal(result.status, 1, `limit=${JSON.stringify(limit)}: ${result.stderr}`)
    assert.match(result.stderr, /--limit must be a positive integer/)
  }
  // A valid --limit passes validation and fails later (missing password).
  const ok = spawnSync(process.execPath, [runner, '--wav', 'not-a-file.wav', '--limit', '2'],
    { encoding: 'utf8', timeout: 5_000, env: { ...process.env, LUNA_ADMIN_PASSWORD: '' } })
  assert.equal(ok.status, 1)
  assert.doesNotMatch(ok.stderr, /--limit/)
  assert.match(ok.stderr, /Workspace password required/)
})

test('benchmark CLI rejects blank --pace and --timeout-sec values instead of defaulting', () => {
  for (const [flag, value, diagnostic] of [
    ['--pace', '', /--pace must be a non-negative number/],
    ['--pace', ' ', /--pace must be a non-negative number/],
    ['--timeout-sec', '', /--timeout-sec must be a positive number/],
    ['--timeout-sec', ' ', /--timeout-sec must be a positive number/],
  ]) {
    const result = spawnSync(process.execPath, [runner, '--wav', 'not-a-file.wav', `${flag}=${value}`],
      { encoding: 'utf8', timeout: 5_000, env: { ...process.env, LUNA_ADMIN_PASSWORD: '' } })
    assert.equal(result.status, 1, `${flag}=${JSON.stringify(value)}: ${result.stderr}`)
    assert.match(result.stderr, diagnostic)
  }
  // Zero pace (stream without waiting) is valid and reaches the later credential check.
  const zero = spawnSync(process.execPath, [runner, '--wav', 'not-a-file.wav', '--pace', '0', '--timeout-sec', '30'],
    { encoding: 'utf8', timeout: 5_000, env: { ...process.env, LUNA_ADMIN_PASSWORD: '' } })
  assert.equal(zero.status, 1)
  assert.doesNotMatch(zero.stderr, /--pace|--timeout-sec/)
  assert.match(zero.stderr, /Workspace password required/)
})

test('effectiveOnsetMs scales speech onset by pace for wall-clock latency', () => {
  assert.equal(effectiveOnsetMs(400, 1), 400)
  assert.equal(effectiveOnsetMs(400, 2), 200)
  assert.equal(effectiveOnsetMs(400, 0.5), 800)
  assert.equal(effectiveOnsetMs(400, 0), 0)
})

function runOfflineBenchmark(dir, ids) {
  const manifest = join(dir, 'manifest.jsonl')
  writeFileSync(join(dir, 'clip.wav'), makeWav(new Int16Array(160).fill(4_000)))
  writeFileSync(manifest, ids.map(id =>
    JSON.stringify({ id, audio_path: 'clip.wav' })).join('\n'))
  const stub = `
    let session = 0
    let clock = 1000
    Date.now = () => clock
    globalThis.fetch = async url => {
      switch (url.pathname) {
        case '/api/config':
          return Response.json({ providers: [{ id: 'fixture', ready: true }] })
        case '/api/community/login':
          return Response.json({ accessToken: 'fixture' })
        case '/api/consumer/ws/session':
          session++
          return session === 1 ? Response.json('fixture failure', { status: 503 })
            : Response.json({ ticket: String(session), sessionId: String(session) })
        default:
          throw new Error('Unexpected fixture endpoint: ' + url.pathname)
      }
    }
    globalThis.WebSocket = class extends EventTarget {
      static OPEN = 1
      readyState = 1
      constructor(url) {
        super()
        this.ticket = new URL(url).searchParams.get('ticket')
        queueMicrotask(() => this.dispatchEvent(new Event('open')))
      }
      close() { this.readyState = 3 }
      send(message) {
        if (typeof message !== 'string') return
        const { type } = JSON.parse(message)
        if (type === 'start') queueMicrotask(() => this.message({ type: 'session_started' }))
        if (type === 'stop') queueMicrotask(() => {
          if (this.ticket === '2') {
            this.dispatchEvent(new Event('error'))
            return
          }
          this.message({ type: 'audio_config', sampleRate: 16000 })
          if (this.ticket === '3') {
            this.message({ type: 'translation_update', text: ' ' })
            this.message({ type: 'translation_update', text: 'First' })
            this.message({ type: 'source_update', text: 'One' })
            this.message({ type: 'translation_done', text: 'First.' })
            this.message({ type: 'translation_done', text: 'First. Second.' })
            this.message({ type: 'source_done', text: 'One.' })
            this.message({ type: 'source_done', text: 'One. Two.' })
          } else {
            this.message({ type: 'translation_delta', text: 'Hello' })
            this.message({ type: 'translation_delta', delta: ' ' })
            this.message({ type: 'translation_delta', text: 'world' })
          }
          this.message({ type: 'audio', audio: Buffer.alloc(3200, 1).toString('base64') })
          this.message({ type: 'state', state: 'finished' })
        })
      }
      message(payload) {
        clock += 10
        this.dispatchEvent(new MessageEvent('message', { data: JSON.stringify(payload) }))
      }
    }
  `
  const result = spawnSync(process.execPath, [
    '--import', 'data:text/javascript;base64,' + Buffer.from(stub).toString('base64'),
    runner, '--manifest', manifest, '--out', dir, '--password', 'fixture', '--pace', '0',
    '--providers', 'fixture',
  ], { encoding: 'utf8', timeout: 5_000 })
  assert.equal(result.status, 0, result.stderr)
  return result
}

test('benchmark CLI records streaming events, cumulative text and failed clips offline', t => {
  const dir = mkdtempSync(join(tmpdir(), 'luna-benchmark-'))
  t.after(() => rmSync(dir, { recursive: true, force: true }))
  const result = runOfflineBenchmark(dir, ['failed', 'disconnected', 'updates', 'deltas'])
  const entries = name => readFileSync(join(dir, name), 'utf8').trim().split('\n').map(line => JSON.parse(line))
  const predictions = entries('predictions.jsonl')
  assert.equal(predictions.length, 4)
  assert.equal(predictions[2].hypothesis, 'First. Second.')
  assert.equal(predictions[2].source, 'One. Two.')
  assert.equal(predictions[3].hypothesis, 'Hello world')
  const events = entries('raw-events.jsonl')
  assert.ok(events.some(e => e.clipId === 'failed' && e.type === 'error' && /fixture failure/.test(e.error)))
  assert.ok(events.some(e => e.clipId === 'disconnected' && e.type === 'error' && /WebSocket/.test(e.error)))
  assert.ok(events.some(e => e.type === 'source_update' && e.text === 'One'))
  assert.ok(events.some(e => e.type === 'translation_delta' && e.text === ' '))
  assert.ok(events.some(e => e.type === 'audio' && e.duration_ms === 100))
  assert.match(result.stdout, /updates: completed=true TTFT=30ms/)
})

const mxLines = rows => rows.map(r => JSON.stringify(r)).join('\n')
const xcOf = n => parseXCometJson(JSON.stringify({
  system_score: 0.9,
  segments: Array.from({ length: n }, () => ({ score: 0.9, errors: [] })),
}))

test('parseMetricXJsonl reports unlabelled rows separately', () => {
  const mx = parseMetricXJsonl(mxLines([{ prediction: 1 }, { prediction: 3 }, { provider: 'luna', prediction: 5 }]))
  assert.deepEqual(mx.unlabelled, { mean: 2, count: 2 })
  assert.equal(mx.count, 3)
})

test('mergeScoresIntoSummary rejects a stale luna/1-clip score set for a 2-clip gemini run', () => {
  const summary = { providers: [{ provider: 'gemini', totalClips: 2 }] }
  assert.throws(() => mergeScoresIntoSummary(summary, {
    metricx: parseMetricXJsonl(mxLines([{ provider: 'luna', prediction: 2 }])),
    xcometByProvider: { gemini: xcOf(1) },
  }), /not in this run: luna/)
})

test('mergeScoresIntoSummary merges per-provider scores when counts match', () => {
  const summary = { providers: [{ provider: 'luna', totalClips: 2 }, { provider: 'openai', totalClips: 1 }] }
  const rows = mergeScoresIntoSummary(summary, {
    metricx: parseMetricXJsonl(mxLines([
      { provider: 'luna', prediction: 1 },
      { provider: 'luna', prediction: 2 },
      { provider: 'openai', prediction: 4 },
    ])),
    xcometByProvider: { luna: xcOf(2) },
  })
  assert.equal(rows[0].metricx24Score, 1.5)
  assert.equal(rows[0].xcometScore, 0.9)
  assert.equal(rows[1].metricx24Score, 4)
  assert.equal(rows[1].xcometScore, undefined)
  assert.equal(summary.providers[0].metricx24Score, undefined)
})

test('mergeScoresIntoSummary allows unlabelled fallback only for a single provider with matching count', () => {
  const summary = { providers: [{ provider: 'gemini', totalClips: 2 }] }
  const rows = mergeScoresIntoSummary(summary, {
    metricx: parseMetricXJsonl(mxLines([{ prediction: 1 }, { prediction: 2 }])),
  })
  assert.equal(rows[0].metricx24Score, 1.5)
  assert.throws(() => mergeScoresIntoSummary(summary, {
    metricx: parseMetricXJsonl(mxLines([{ prediction: 1 }])),
  }), /1 row\(s\).*2 clip/)
  assert.throws(() => mergeScoresIntoSummary(
    { providers: [{ provider: 'a', totalClips: 1 }, { provider: 'b', totalClips: 1 }] },
    { metricx: parseMetricXJsonl(mxLines([{ prediction: 1 }])) },
  ), /unlabelled rows/)
})

test('mergeScoresIntoSummary rejects mixed labelled and unlabelled rows', () => {
  const summary = { providers: [{ provider: 'gemini', totalClips: 2 }] }
  assert.throws(() => mergeScoresIntoSummary(summary, {
    metricx: parseMetricXJsonl(mxLines([{ provider: 'gemini', prediction: 1 }, { prediction: 2 }])),
  }), /mixes/)
})

test('mergeScoresIntoSummary rejects count mismatches and skips checks without totalClips', () => {
  assert.throws(() => mergeScoresIntoSummary(
    { providers: [{ provider: 'luna', totalClips: 2 }] },
    { metricx: parseMetricXJsonl(mxLines([{ provider: 'luna', prediction: 1 }])) },
  ), /1 row\(s\)/)
  assert.throws(() => mergeScoresIntoSummary(
    { providers: [{ provider: 'luna', totalClips: 2 }] },
    { xcometByProvider: { luna: xcOf(3) } },
  ), /3 segment/)
  const rows = mergeScoresIntoSummary(
    { providers: [{ provider: 'luna' }] },
    { metricx: parseMetricXJsonl(mxLines([{ provider: 'luna', prediction: 1 }])), xcometByProvider: { luna: xcOf(5) } },
  )
  assert.equal(rows[0].metricx24Score, 1)
  assert.equal(rows[0].xcometScore, 0.9)
})

test('parseXCometJson counts segments with null scores; system_score-only skips the count check', () => {
  const xc = parseXCometJson(JSON.stringify([{ COMET: 0.8 }, { COMET: null }]))
  assert.equal(xc.segmentCount, 1)
  assert.equal(xc.entryCount, 2)
  const summary = { providers: [{ provider: 'luna', totalClips: 2 }] }
  assert.equal(mergeScoresIntoSummary(summary, { xcometByProvider: { luna: xc } })[0].xcometScore, 0.8)

  const only = parseXCometJson(JSON.stringify({ system_score: 0.7 }))
  assert.equal(only.entryCount, 0)
  assert.equal(mergeScoresIntoSummary(summary, { xcometByProvider: { luna: only } })[0].xcometScore, 0.7)
})

const runCli = dir => spawnSync(process.execPath, [fileURLToPath(new URL('./merge-scores.mjs', import.meta.url)), '--dir', dir], { encoding: 'utf8' })

const score = fileURLToPath(new URL('./score.mjs', import.meta.url))
const metricxName = 'scores-metricx24.jsonl'
const xcometName = 'scores-xcomet-fixture.json'
const metricxOutput = mxLines([{ provider: 'fixture', prediction: 1 }, { provider: 'fixture', prediction: 2 }])
const xcometOutput = JSON.stringify({ system_score: 0.9, segments: [{ score: 0.9 }, { score: 0.9 }] })

function makeRun(t) {
  const dir = mkdtempSync(join(tmpdir(), 'merge-scores-'))
  t.after(() => rmSync(dir, { recursive: true, force: true }))
  runOfflineBenchmark(dir, ['one', 'two'])
  return dir
}

// Stand in for the external scorer, writing only to its requested output path.
function runScorer(dir, script, ...args) {
  return spawnSync(process.execPath, [score, process.execPath, '-e', script, '--', ...args],
    { cwd: dir, encoding: 'utf8', timeout: 5_000 })
}

function scoreFixture(dir, name, text) {
  const args = name === metricxName
    ? ['--input_file', 'predictions.jsonl', '--output_file', name]
    : ['-s', 'xcomet/fixture/src.txt', '-t', 'xcomet/fixture/hyp.txt', '-r', 'xcomet/fixture/ref.txt', '--to_json', name]
  const result = runScorer(dir, `require('node:fs').writeFileSync(process.argv.at(-1), ${JSON.stringify(text)})`, ...args)
  assert.equal(result.status, 0, result.stderr)
  assert.equal(readFileSync(join(dir, name), 'utf8'), text)
}

function assertMergeRejected(dir, reason) {
  const snapshot = () => ['config.json', 'summary.json', 'README.md'].map(name => readFileSync(join(dir, name), 'utf8'))
  const before = snapshot()
  const result = runCli(dir)
  assert.equal(result.status, 1, result.stderr)
  assert.match(result.stderr, /^\[merge-scores\] /)
  assert.match(result.stderr, reason)
  assert.deepEqual(snapshot(), before)
}

test('merge-scores CLI still checks provider labels and xCOMET segment counts for bound scores', t => {
  const dir = makeRun(t)
  scoreFixture(dir, xcometName, JSON.stringify({ system_score: 0.9, segments: [{ score: 0.9 }] }))
  assertMergeRejected(dir, /1 segment\(s\).*2 clip/)
  scoreFixture(dir, metricxName, mxLines([{ provider: 'luna', prediction: 2 }]))
  assertMergeRejected(dir, /not in this run: luna/)
})

test('merge-scores CLI merges matching scores and writes config, summary and README', t => {
  const dir = makeRun(t)
  scoreFixture(dir, metricxName, metricxOutput)
  scoreFixture(dir, xcometName, xcometOutput)
  const res = runCli(dir)
  assert.equal(res.status, 0, res.stderr)
  const row = JSON.parse(readFileSync(join(dir, 'summary.json'), 'utf8')).providers[0]
  assert.equal(row.metricx24Score, 1.5)
  assert.equal(row.xcometScore, 0.9)
  assert.equal(JSON.parse(readFileSync(join(dir, 'config.json'), 'utf8')).scorers.length, 2)
  assert.match(readFileSync(join(dir, 'README.md'), 'utf8'), /0\.9 \| 1\.5/)
  assert.equal(runCli(dir).status, 0, 'updating scorers must not invalidate the run')
})

test('reusing a directory rejects both old score files even for the same provider and clip count', t => {
  const dir = makeRun(t)
  scoreFixture(dir, metricxName, metricxOutput)
  scoreFixture(dir, xcometName, xcometOutput)
  runOfflineBenchmark(dir, ['six', 'ten'])
  assertMergeRejected(dir, /digest.*scores-metricx24/)
  scoreFixture(dir, metricxName, metricxOutput)
  assertMergeRejected(dir, /digest.*scores-xcomet-fixture/)
})

test('merge-scores CLI rejects changed inputs, replaced scores and missing sidecars', t => {
  const dir = makeRun(t)
  scoreFixture(dir, metricxName, metricxOutput)
  for (const name of ['dataset-manifest.jsonl', 'predictions.jsonl']) {
    const file = join(dir, name)
    const original = readFileSync(file, 'utf8')
    writeFileSync(file, original.replace('one', 'six'))
    assertMergeRejected(dir, /Run digest mismatch/)
    writeFileSync(file, original)
  }
  writeFileSync(join(dir, metricxName), metricxOutput.replace('1', '7'))
  assertMergeRejected(dir, /Mismatched digest.*scores-metricx24/)
  rmSync(join(dir, `${metricxName}.digest`))
  assertMergeRejected(dir, /Missing digest.*scores-metricx24/)
})

test('an unsuccessful scorer cannot bind or replace a leftover file', t => {
  const dir = makeRun(t)
  writeFileSync(join(dir, metricxName), metricxOutput)
  for (const script of [
    'process.exit(0)',
    `require('node:fs').writeFileSync(process.argv.at(-1), 'partial'); process.exit(2)`,
  ]) {
    const result = runScorer(dir, script, '--input_file', 'predictions.jsonl', '--output_file', metricxName)
    assert.equal(result.status, 1, result.stderr)
    assert.equal(readFileSync(join(dir, metricxName), 'utf8'), metricxOutput)
    assertMergeRejected(dir, /Missing digest.*scores-metricx24/)
  }
})

test('scoring rejects a different run or provider as input before launching the scorer', t => {
  const dir = makeRun(t)
  const mx = runScorer(dir, 'process.exit(2)', '--input_file', '../old/predictions.jsonl', '--output_file', metricxName)
  assert.equal(mx.status, 1)
  assert.match(mx.stderr, /Expected --input_file/)
  const xc = runScorer(dir, 'process.exit(2)', '-s', 'xcomet/fixture/src.txt', '-t', 'xcomet/luna/hyp.txt', '--to_json', xcometName)
  assert.equal(xc.status, 1)
  assert.match(xc.stderr, /Expected -t/)
})

test('merge-scores CLI refuses to use an unbound summary', t => {
  const dir = makeRun(t)
  scoreFixture(dir, metricxName, metricxOutput)
  const file = join(dir, 'summary.json')
  const { providers } = JSON.parse(readFileSync(file, 'utf8'))
  writeFileSync(file, JSON.stringify({ providers }))
  assertMergeRejected(dir, /Missing or mismatched run digest/)
})
