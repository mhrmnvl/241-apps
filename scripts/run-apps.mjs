#!/usr/bin/env bun
import { affectedApps, discoverApps } from './affected-apps.mjs'

export async function runPool(tasks, limit) {
  const results = new Array(tasks.length)
  let next = 0
  async function worker() {
    while (next < tasks.length) {
      const index = next++
      results[index] = await tasks[index]().catch((error) => {
        console.error(error.message)
        return 1
      })
    }
  }
  await Promise.all(Array.from({ length: limit }, worker))
  return results
}

export async function forward(stream, prefix, write) {
  const decoder = new TextDecoder()
  let pending = ''
  for await (const chunk of stream) {
    const lines = (pending + decoder.decode(chunk, { stream: true })).split(
      '\n',
    )
    pending = lines.pop()
    for (const line of lines) write(`${prefix}${line}`)
  }
  if (pending) write(`${prefix}${pending}`)
}

async function runApp(app, script) {
  const child = Bun.spawn(['bun', 'run', script], {
    cwd: `apps/${app}`,
    stdout: 'pipe',
    stderr: 'pipe',
  })
  await Promise.all([
    forward(child.stdout, `[${app}] `, console.log),
    forward(child.stderr, `[${app}] `, console.error),
  ])
  const code = await child.exited
  return child.signalCode ? 1 : code
}

function git(...args) {
  const result = Bun.spawnSync(['git', ...args])
  if (result.exitCode !== 0) throw new Error(result.stderr.toString().trim())
  return result.stdout.toString()
}

function changedPaths() {
  const base = git('merge-base', 'dev', 'HEAD').trim()
  return [
    git('diff', '-z', '--name-only', '--no-renames', base),
    git('ls-files', '-z', '--others', '--exclude-standard'),
  ]
    .join('')
    .split('\0')
}

function concurrency(value) {
  if (!value) return 2
  if (/^[1-9]\d*$/.test(value)) return Number(value)
  throw new Error(
    `FE_APPS_CONCURRENCY must be a positive whole number, got "${value}"`,
  )
}

function selectApps(names, changed) {
  const all = discoverApps()
  const unknown = names.filter((name) => !all.includes(name))
  if (unknown.length > 0) throw new Error(`unknown app: ${unknown.join(', ')}`)
  const selected = names.length > 0 ? names : all
  return changed ? affectedApps(changedPaths(), selected) : selected
}

async function main([script, ...args]) {
  if (!script)
    throw new Error('usage: run-apps.mjs <script> [app...] [--changed]')
  const limit = concurrency(process.env.FE_APPS_CONCURRENCY)
  const names = args.filter((arg) => arg !== '--changed')
  const apps = selectApps(names, args.includes('--changed'))
  if (apps.length === 0) {
    console.log('no affected apps')
    return 0
  }
  const seconds = []
  const codes = await runPool(
    apps.map((app, index) => async () => {
      const started = performance.now()
      const code = await runApp(app, script)
      seconds[index] = Math.round((performance.now() - started) / 1000)
      return code
    }),
    limit,
  )
  console.log(`\nSummary (${script}, concurrency ${limit})`)
  apps.forEach((app, index) => {
    const status = codes[index] === 0 ? 'PASS' : 'FAIL'
    console.log(`${status}  ${app}  ${seconds[index]}s`)
  })
  return codes.every((code) => code === 0) ? 0 : 1
}

if (import.meta.main) {
  process.exitCode = await main(process.argv.slice(2)).catch((error) => {
    console.error(error.message)
    return 1
  })
}
