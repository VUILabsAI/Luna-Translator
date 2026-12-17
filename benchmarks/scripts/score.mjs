#!/usr/bin/env node
/** Run a scorer from the result directory, keeping its raw output unmodified. */
import { spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs'
import { basename, join, resolve } from 'node:path'
import { readBenchmarkRun, scoreDigest } from './benchmark-lib.mjs'

function main() {
  const [command, ...args] = process.argv.slice(2)
  const filename = args.pop()
  const { config, summary } = readBenchmarkRun('.')
  const metricx = args.at(-1) === '--output_file' && filename === 'scores-metricx24.jsonl'
  const xcomet = args.at(-1) === '--to_json'
    && summary.providers.find(row => filename === `scores-xcomet-${row.provider}.json`)
  if (!(metricx || xcomet) || basename(filename) !== filename) {
    throw new Error('End the scorer command with --output_file scores-metricx24.jsonl or --to_json scores-xcomet-<provider>.json for this run.')
  }
  // Don't attribute another directory's predictions or another provider's
  // hypotheses to this run just because the output name matches.
  function checkInput(flag, path) {
    const i = args.indexOf(flag)
    if (i < 0 || i !== args.lastIndexOf(flag) || resolve(args[i + 1]) !== resolve(path)) {
      throw new Error(`Expected ${flag} ${path} for ${filename}`)
    }
  }
  if (metricx) {
    checkInput('--input_file', 'predictions.jsonl')
  } else {
    const dir = join('xcomet', xcomet.provider)
    checkInput('-s', join(dir, 'src.txt'))
    checkInput('-t', join(dir, 'hyp.txt'))
    if (args.includes('-r')) checkInput('-r', join(dir, 'ref.txt'))
  }

  // A failed or silent scorer must never attach this run's digest to an old file.
  const tmp = mkdtempSync('.score-')
  try {
    const output = join(tmp, filename)
    const result = spawnSync(command, [...args, output], { stdio: 'inherit' })
    if (result.error) throw result.error
    if (result.status !== 0) throw new Error(`Scorer failed: ${result.signal || result.status}`)
    const bytes = readFileSync(output)
    if (!bytes.length) throw new Error(`Scorer produced an empty ${filename}`)
    const digest = scoreDigest(config.runDigest, filename, bytes)
    writeFileSync(`${output}.digest`, `${digest}\n`)
    renameSync(output, filename)
    renameSync(`${output}.digest`, `${filename}.digest`)
  } finally {
    rmSync(tmp, { recursive: true, force: true })
  }
}

try {
  main()
} catch (err) {
  console.error(`[score] ${err.message}`)
  process.exit(1)
}
