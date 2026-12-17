import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { dirname, isAbsolute, join, resolve } from 'node:path'

export const EXPECTED_SAMPLE_RATE = 16_000
export const CHUNK_MS = 100
export const CHUNK_BYTES = (EXPECTED_SAMPLE_RATE * 2 * CHUNK_MS) / 1000 // 3200 bytes
export const STOP_SILENCE_MS = 1_200
export const SPEECH_ONSET_RMS_THRESHOLD = 0.008

/**
 * Parse an uncompressed 16 kHz, 16-bit signed little-endian mono PCM WAV buffer.
 */
export function parsePcm16Wav(buf) {
  const bytes = buf instanceof Uint8Array ? buf : new Uint8Array(buf)
  if (bytes.byteLength < 44) {
    throw new Error(`WAV file too short (${bytes.byteLength} bytes)`)
  }
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength)
  const str = (offset, len) => Buffer.from(bytes.buffer, bytes.byteOffset + offset, len).toString('ascii')
  if (str(0, 4) !== 'RIFF' || str(8, 4) !== 'WAVE') {
    throw new Error('Unsupported audio format: expected RIFF/WAVE header')
  }
  let offset = 12
  let audioFormat = 0
  let channels = 0
  let sampleRate = 0
  let bitsPerSample = 0
  let dataStart = -1
  let dataLength = 0

  while (offset + 8 <= bytes.byteLength) {
    const chunkId = str(offset, 4)
    const chunkSize = view.getUint32(offset + 4, true)
    const chunkBody = offset + 8
    if (chunkBody + chunkSize > bytes.byteLength) {
      throw new Error(`Truncated WAV chunk "${chunkId}"`)
    }
    if (chunkId === 'fmt ') {
      if (chunkSize < 16) throw new Error('Invalid WAV fmt chunk')
      audioFormat = view.getUint16(chunkBody, true)
      channels = view.getUint16(chunkBody + 2, true)
      sampleRate = view.getUint32(chunkBody + 4, true)
      bitsPerSample = view.getUint16(chunkBody + 14, true)
    } else if (chunkId === 'data') {
      dataStart = chunkBody
      dataLength = chunkSize
      break
    }
    offset = chunkBody + chunkSize + (chunkSize % 2)
  }

  if (audioFormat !== 1) throw new Error(`Expected PCM format 1, got ${audioFormat}`)
  if (channels !== 1) throw new Error(`Expected mono (1 channel), got ${channels}`)
  if (bitsPerSample !== 16) throw new Error(`Expected 16-bit PCM, got ${bitsPerSample}-bit`)
  if (sampleRate !== EXPECTED_SAMPLE_RATE) {
    throw new Error(`Expected ${EXPECTED_SAMPLE_RATE} Hz WAV, got ${sampleRate} Hz`)
  }
  if (dataStart < 0 || dataLength < 2) {
    throw new Error('WAV file contains no PCM data chunk')
  }

  const pcmBytes = bytes.subarray(dataStart, dataStart + dataLength)
  const durationSec = Number((pcmBytes.byteLength / (sampleRate * 2)).toFixed(3))
  return { sampleRate, channels, bitsPerSample, pcmBytes, durationSec }
}

/** Normalized RMS energy in [0, 1] for little-endian signed 16-bit PCM. */
export function pcm16Rms(pcm) {
  const sampleCount = Math.floor(pcm.byteLength / 2)
  if (sampleCount <= 0) return 0
  const view = new DataView(pcm.buffer, pcm.byteOffset, sampleCount * 2)
  let sumSq = 0
  for (let i = 0; i < sampleCount * 2; i += 2) {
    const s = view.getInt16(i, true) / 32768
    sumSq += s * s
  }
  return Math.sqrt(sumSq / sampleCount)
}

/** Detect the first frame offset (ms) whose RMS >= threshold, or 0 if none crosses. */
export function detectSpeechOnsetMs(pcmBytes, threshold = SPEECH_ONSET_RMS_THRESHOLD) {
  for (let offset = 0, idx = 0; offset < pcmBytes.byteLength; offset += CHUNK_BYTES, idx += 1) {
    const slice = pcmBytes.subarray(offset, Math.min(offset + CHUNK_BYTES, pcmBytes.byteLength))
    if (pcm16Rms(slice) >= threshold) return idx * CHUNK_MS
  }
  return 0
}

/**
 * Wall-clock offset of speech onset at the relay. Audio is sent every
 * CHUNK_MS / pace, so onset in the stream lands at onsetMs / pace. pace 0 sends
 * without waiting, so there is no pacing delay to subtract.
 */
export function effectiveOnsetMs(onsetMs, pace) {
  return pace > 0 ? onsetMs / pace : 0
}

/** Compute nearest-rank percentile (e.g. p=50 or p=90) over finite numbers. */
export function percentile(values, p) {
  const sorted = values.filter(v => typeof v === 'number' && Number.isFinite(v)).sort((a, b) => a - b)
  if (sorted.length === 0) return null
  const rank = Math.ceil((p / 100) * sorted.length)
  const idx = Math.min(sorted.length - 1, Math.max(0, rank - 1))
  return Math.round(sorted[idx])
}

/** Compute hotword target hit rate across predictions that declare `hotwords`. */
export function computeHotwordHitRate(items) {
  let total = 0
  let hits = 0
  for (const item of items) {
    const hotwords = Array.isArray(item.hotwords) ? item.hotwords : []
    const hyp = String(item.hypothesis || '').toLowerCase()
    for (const hw of hotwords) {
      const target = String(hw?.target || '').trim().toLowerCase()
      if (!target) continue
      total += 1
      if (hyp.includes(target)) hits += 1
    }
  }
  if (total === 0) return null
  return Number(((hits / total) * 100).toFixed(1))
}

/** Parse a manifest.jsonl file into clip descriptors. */
export function loadManifest(manifestPath) {
  const baseDir = dirname(resolve(manifestPath))
  const lines = readFileSync(manifestPath, 'utf8')
    .split(/\r?\n/)
    .map(l => l.trim())
    .filter(Boolean)
  return lines.map((line, i) => {
    const row = JSON.parse(line)
    if (!row.id || !row.audio_path) {
      throw new Error(`Manifest line ${i + 1} requires "id" and "audio_path"`)
    }
    const resolvedAudio = isAbsolute(row.audio_path) ? row.audio_path : resolve(baseDir, row.audio_path)
    return { ...row, resolved_audio_path: resolvedAudio }
  })
}

// Include the actual selected manifest and hypotheses, not the input path or
// just the clip count. Merging changes `scorers`, so exclude it from the identity.
export function computeRunDigest(config, manifest, predictions) {
  const { generatedAtUtc, sourceLanguage, targetLanguage, providers } = config
  return createHash('sha256')
    .update(JSON.stringify([generatedAtUtc, sourceLanguage, targetLanguage, providers]))
    .update('\0').update(manifest).update('\0').update(predictions)
    .digest('hex')
}

export function readBenchmarkRun(dir) {
  const config = JSON.parse(readFileSync(join(dir, 'config.json'), 'utf8'))
  const summary = JSON.parse(readFileSync(join(dir, 'summary.json'), 'utf8'))
  if (!config.runDigest || config.runDigest !== summary.runDigest) {
    throw new Error('Missing or mismatched run digest in config.json and summary.json. Re-run the benchmark.')
  }
  const digest = computeRunDigest(
    config,
    readFileSync(join(dir, 'dataset-manifest.jsonl')),
    readFileSync(join(dir, 'predictions.jsonl')),
  )
  if (digest !== config.runDigest) {
    throw new Error('Run digest mismatch: check config.json, dataset-manifest.jsonl and predictions.jsonl.')
  }
  return { config, summary }
}

// Bind the unmodified scorer output to both the run and its provider-specific filename.
export function scoreDigest(runDigest, filename, bytes) {
  return createHash('sha256').update(`${runDigest}\0${filename}\0`).update(bytes).digest('hex')
}

/**
 * Parse `comet-score --to_json` output (supports both flat object and keyed dict shapes).
 */
export function parseXCometJson(rawText) {
  const parsed = JSON.parse(rawText)
  let entries = []
  if (Array.isArray(parsed)) {
    entries = parsed
  } else if (parsed && typeof parsed === 'object') {
    if (Array.isArray(parsed.segments) || typeof parsed.system_score === 'number') {
      return {
        systemScore: typeof parsed.system_score === 'number' ? Number(parsed.system_score.toFixed(4)) : null,
        segmentCount: Array.isArray(parsed.segments) ? parsed.segments.length : 0,
        entryCount: Array.isArray(parsed.segments) ? parsed.segments.length : 0,
        errorSpans: Array.isArray(parsed.segments)
          ? parsed.segments.reduce((n, seg) => n + (Array.isArray(seg.errors) ? seg.errors.length : 0), 0)
          : 0,
      }
    }
    const firstKey = Object.keys(parsed)[0]
    if (firstKey && Array.isArray(parsed[firstKey])) {
      entries = parsed[firstKey]
    }
  }
  const scores = entries.map(e => e?.COMET ?? e?.score).filter(v => typeof v === 'number' && Number.isFinite(v))
  const mean = scores.length > 0 ? Number((scores.reduce((a, b) => a + b, 0) / scores.length).toFixed(4)) : null
  const errorSpans = entries.reduce((n, seg) => n + (Array.isArray(seg?.errors) ? seg.errors.length : 0), 0)
  return { systemScore: mean, segmentCount: scores.length, entryCount: entries.length, errorSpans }
}

/**
 * Parse `metricx24.predict` JSONL output (each line has `prediction` in [0, 25], lower is better).
 */
export function parseMetricXJsonl(rawText) {
  const lines = rawText.split(/\r?\n/).map(l => l.trim()).filter(Boolean)
  const scores = []
  const byProvider = new Map()
  const unlabelledScores = []
  for (const line of lines) {
    const row = JSON.parse(line)
    const val = row.prediction ?? row.score
    if (typeof val !== 'number' || !Number.isFinite(val)) continue
    scores.push(val)
    if (row.provider) {
      const list = byProvider.get(row.provider) || []
      list.push(val)
      byProvider.set(row.provider, list)
    } else {
      unlabelledScores.push(val)
    }
  }
  const avg = arr => (arr.length > 0 ? Number((arr.reduce((a, b) => a + b, 0) / arr.length).toFixed(3)) : null)
  const perProvider = {}
  for (const [provider, list] of byProvider.entries()) {
    perProvider[provider] = { mean: avg(list), count: list.length }
  }
  return {
    overallMean: avg(scores),
    count: scores.length,
    perProvider,
    unlabelled: { mean: avg(unlabelledScores), count: unlabelledScores.length },
  }
}

/**
 * Pure merge decision for score files. Returns new provider rows with
 * `xcometScore` / `xcometErrorSpans` / `metricx24Score` filled in, or throws an
 * Error when a score file does not belong to this run (foreign provider label,
 * or row/segment count different from the run's `totalClips`).
 * Count checks are skipped for rows without a numeric `totalClips` (older summaries).
 */
export function mergeScoresIntoSummary(summary, { metricx = null, xcometByProvider = {} } = {}) {
  const rows = Array.isArray(summary?.providers) ? summary.providers : []
  const names = rows.map(r => r.provider)
  const hasClips = row => typeof row.totalClips === 'number' && Number.isFinite(row.totalClips)

  let metricxFallback = null
  if (metricx) {
    const labelled = Object.keys(metricx.perProvider || {})
    const foreign = labelled.filter(p => !names.includes(p))
    if (foreign.length > 0) {
      throw new Error(`MetricX file has rows for provider(s) not in this run: ${foreign.join(', ')} (run has: ${names.join(', ') || 'none'}). Stale or foreign score file?`)
    }
    const unlabelledCount = metricx.unlabelled?.count ?? 0
    if (unlabelledCount > 0) {
      if (labelled.length > 0) {
        throw new Error('MetricX file mixes provider-labelled and unlabelled rows; cannot tell which provider the unlabelled rows belong to.')
      }
      if (names.length !== 1) {
        throw new Error(`MetricX file has unlabelled rows but the run has ${names.length} providers; add a "provider" field to each row.`)
      }
      metricxFallback = metricx.unlabelled
    }
  }

  return rows.map(row => {
    const next = { ...row }
    const xc = xcometByProvider[row.provider]
    if (xc) {
      // entryCount counts segments regardless of score validity; 0 with a system score means no segment list (skip check).
      const xcCountKnown = xc.entryCount > 0 || xc.systemScore === null
      if (hasClips(row) && xcCountKnown && xc.entryCount !== row.totalClips) {
        throw new Error(`xCOMET file for "${row.provider}" has ${xc.entryCount} segment(s) but the run has ${row.totalClips} clip(s).`)
      }
      next.xcometScore = xc.systemScore
      next.xcometErrorSpans = xc.errorSpans
    }
    const mx = metricx?.perProvider?.[row.provider] || metricxFallback
    if (mx) {
      if (hasClips(row) && mx.count !== row.totalClips) {
        throw new Error(`MetricX file has ${mx.count} row(s) for "${row.provider}" but the run has ${row.totalClips} clip(s).`)
      }
      next.metricx24Score = mx.mean
    }
    return next
  })
}

function fmtMs(val) {
  return val === null || val === undefined ? '—' : `${val} ms`
}

function fmtNum(val, suffix = '') {
  return val === null || val === undefined ? '*Pending*' : `${val}${suffix}`
}

/** Render a GitHub-ready Markdown benchmark report from config & summary. */
export function renderMarkdownReport(config, summary) {
  const lines = [
    `# Model Benchmark Report: ${config.track || 'custom'} (${config.sourceLanguage} → ${config.targetLanguage})`,
    '',
    `- **Generated (UTC):** ${config.generatedAtUtc}`,
    `- **Luna build SHA:** \`${config.buildSha || 'unknown'}\``,
    `- **Track / Dataset:** \`${config.track || 'custom'}\` (${config.clipCount} clip(s))`,
    `- **Language Pair:** \`${config.sourceLanguage} → ${config.targetLanguage}\``,
    `- **Stream Pace:** \`${config.pace}x\``,
    `- **Network Region:** ${config.region || 'unspecified'}`,
    `- **Scorers:** ${config.scorers?.length ? config.scorers.join(' · ') : 'Run xCOMET & MetricX-24 commands below, then `merge-scores.mjs`'}`,
    '',
    '## 1. Uploaded Process & Result Artifacts',
    '',
    '- [x] `config.json` (non-secret run configuration)',
    '- [x] `dataset-manifest.jsonl` (exact clips, durations, transcripts & references)',
    '- [x] `raw-events.jsonl` (timestamped WebSocket streaming trace)',
    '- [x] `predictions.jsonl` (raw hypotheses for MetricX-24 & independent re-scoring)',
    '- [x] `xcomet/<provider>/{src.txt,hyp.txt,ref.txt}` (ready for `comet-score`)',
    '- [x] `summary.json` (machine-readable aggregate metrics)',
    '',
    '## 2. Quantitative Results',
    '',
    '| Provider | Model | Completed | TTFT (P50 / P90) | TTFA (P50 / P90) | xCOMET (↑) | MetricX-24 (↓) | Term Hit | Output Audio |',
    '|---|---|---:|---|---|---|---|---|---|',
  ]

  for (const row of summary.providers || []) {
    const ttft = row.ttftP50Ms !== null ? `${fmtMs(row.ttftP50Ms)} / ${fmtMs(row.ttftP90Ms)}` : '—'
    const ttfa = row.ttfaP50Ms !== null ? `${fmtMs(row.ttfaP50Ms)} / ${fmtMs(row.ttfaP90Ms)}` : '—'
    const xcomet = fmtNum(row.xcometScore)
    const metricx = fmtNum(row.metricx24Score)
    const hotword = row.hotwordHitRatePct === null || row.hotwordHitRatePct === undefined ? '—' : `${row.hotwordHitRatePct}%`
    const audioSec = `${Number(row.totalOutputAudioSec || 0).toFixed(2)} s`
    lines.push(
      `| **${row.provider}** | \`${row.model || row.provider}\` | ${row.completedClips}/${row.totalClips} | ${ttft} | ${ttfa} | ${xcomet} | ${metricx} | ${hotword} | ${audioSec} |`,
    )
  }

  lines.push(
    '',
    '## 3. Score with `xCOMET` & `MetricX-24`',
    '',
    '```sh',
    '# Run from this result directory. Adjust the scripts path for a custom --out.',
    'scripts=../../scripts',
    '',
    '# 1. Score each provider with xCOMET ([0, 1], higher is better + error spans):',
  )
  for (const row of summary.providers || []) {
    lines.push(
      `node "$scripts/score.mjs" comet-score -s xcomet/${row.provider}/src.txt -t xcomet/${row.provider}/hyp.txt -r xcomet/${row.provider}/ref.txt --model Unbabel/XCOMET-XL --to_json scores-xcomet-${row.provider}.json`,
    )
  }
  lines.push(
    '',
    '# 2. Score all predictions with MetricX-24 ([0, 25] MQM error scale, lower is better; add --qe if reference is empty):',
    'node "$scripts/score.mjs" python -m metricx24.predict \\',
    '  --tokenizer google/mt5-xl \\',
    '  --model_name_or_path google/metricx-24-hybrid-xl-v2p6 \\',
    '  --max_input_length 1536 \\',
    '  --batch_size 1 \\',
    '  --input_file predictions.jsonl \\',
    '  --output_file scores-metricx24.jsonl',
    '',
    '# 3. Keep each raw score file with its .digest sidecar, then merge:',
    'node "$scripts/merge-scores.mjs" --dir .',
    '```',
    '',
  )

  return lines.join('\n')
}
