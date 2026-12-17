#!/usr/bin/env node
/**
 * Merge raw xCOMET (`scores-xcomet-<provider>.json`) and MetricX-24
 * (`scores-metricx24.jsonl`) score files into `summary.json` and regenerate
 * the leaderboard `README.md` inside a benchmark result directory.
 */
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { mergeScoresIntoSummary, parseMetricXJsonl, parseXCometJson, renderMarkdownReport } from './benchmark-lib.mjs'

function parseArgs(argv) {
  const args = {}
  for (let i = 0; i < argv.length; i += 1) {
    if (argv[i].startsWith('--') && argv[i + 1] && !argv[i + 1].startsWith('--')) {
      args[argv[i].slice(2)] = argv[i + 1]
      i += 1
    }
  }
  return args
}

const args = parseArgs(process.argv.slice(2))
if (!args.dir) {
  console.error('Usage: node benchmarks/scripts/merge-scores.mjs --dir <result-dir> [--xcomet-model Unbabel/XCOMET-XL] [--metricx-model google/metricx-24-hybrid-xl-v2p6]')
  process.exit(1)
}

const dir = resolve(args.dir)
const config = JSON.parse(readFileSync(join(dir, 'config.json'), 'utf8'))
const summary = JSON.parse(readFileSync(join(dir, 'summary.json'), 'utf8'))
const scorers = new Set(Array.isArray(config.scorers) ? config.scorers : [])

let metricxParsed = null
const metricxFile = join(dir, 'scores-metricx24.jsonl')
if (existsSync(metricxFile)) {
  metricxParsed = parseMetricXJsonl(readFileSync(metricxFile, 'utf8'))
  scorers.add(args['metricx-model'] || 'MetricX-24 ([0, 25] ↓)')
}

const xcometByProvider = {}
for (const row of summary.providers || []) {
  const xcometFile = join(dir, `scores-xcomet-${row.provider}.json`)
  if (existsSync(xcometFile)) {
    xcometByProvider[row.provider] = parseXCometJson(readFileSync(xcometFile, 'utf8'))
    scorers.add(args['xcomet-model'] || 'xCOMET ([0, 1] ↑)')
  }
}

try {
  summary.providers = mergeScoresIntoSummary(summary, { metricx: metricxParsed, xcometByProvider })
} catch (err) {
  console.error(`[merge-scores] ${err.message}`)
  process.exit(1)
}

for (const row of summary.providers) {
  const scored = row.xcometScore !== undefined || row.metricx24Score !== undefined
  if (scored && !(typeof row.totalClips === 'number' && Number.isFinite(row.totalClips))) {
    console.warn(`[merge-scores] Warning: "${row.provider}" has no totalClips in summary.json; score count checks were skipped.`)
  }
}

config.scorers = [...scorers]
writeFileSync(join(dir, 'config.json'), `${JSON.stringify(config, null, 2)}\n`, 'utf8')
writeFileSync(join(dir, 'summary.json'), `${JSON.stringify(summary, null, 2)}\n`, 'utf8')
writeFileSync(join(dir, 'README.md'), renderMarkdownReport(config, summary), 'utf8')
console.log(`[merge-scores] Updated summary.json and README.md in ${dir}`)
