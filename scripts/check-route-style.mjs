#!/usr/bin/env node
import { readdir, readFile } from 'node:fs/promises'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const SKIPPED_DIRS = new Set(['node_modules', 'dist', '__tests__'])

const RULES = [
  [
    /\bcomponent:\s*[A-Za-z_$][\w$.]*\s*(?=[,}\n])/g,
    'route component must be lazy: () => import(...)',
  ],
  [
    /\bcomponents:\s*\{[^}]*?:\s*[A-Za-z_$][\w$.]*\s*(?=[,}\n])/g,
    'route components must be lazy: () => import(...)',
  ],
  [
    /^[ \t]*import\s+(?!type\b)[^'"();]*?['"][^'"]+\.vue['"]/gm,
    'router files must not import .vue files statically',
  ],
]

function createsRoutes(file, source) {
  return (
    path.basename(file) === 'routes.ts' ||
    /\b(RouteRecordRaw|createRouter)\b/.test(source)
  )
}

export function routeStyleProblems(file, source) {
  if (!createsRoutes(file, source)) return []
  return RULES.flatMap(([pattern, message]) =>
    [...source.matchAll(pattern)].map((match) => {
      const line = source.slice(0, match.index).split('\n').length
      return `${file}:${line}: ${message}`
    }),
  )
}

async function sourceFiles(dir) {
  const entries = await readdir(dir, { withFileTypes: true }).catch(() => [])
  const nested = await Promise.all(
    entries.map((entry) => {
      const full = path.join(dir, entry.name)
      if (entry.isDirectory())
        return SKIPPED_DIRS.has(entry.name) ? [] : sourceFiles(full)
      return /(?<!\.spec|\.test|\.d)\.ts$/.test(entry.name) ? [full] : []
    }),
  )
  return nested.flat()
}

async function main() {
  const problems = []
  for (const group of ['apps', 'packages']) {
    for (const name of await readdir(group)) {
      for (const file of await sourceFiles(path.join(group, name, 'src'))) {
        const source = await readFile(file, 'utf8')
        problems.push(...routeStyleProblems(file, source))
      }
    }
  }
  if (problems.length > 0) {
    console.error(problems.join('\n'))
    process.exit(1)
  }
  console.log('ok route style')
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await main()
