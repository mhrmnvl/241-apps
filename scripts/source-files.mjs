import { readdir, readFile } from 'node:fs/promises'
import path from 'node:path'

const SKIPPED_DIRS = new Set(['node_modules', 'dist', '__tests__'])

async function sourceFiles(dir, pattern) {
  const entries = await readdir(dir, { withFileTypes: true }).catch(() => [])
  const nested = await Promise.all(
    entries.map((entry) => {
      const full = path.join(dir, entry.name)
      if (entry.isDirectory())
        return SKIPPED_DIRS.has(entry.name) ? [] : sourceFiles(full, pattern)
      return pattern.test(entry.name) ? [full] : []
    }),
  )
  return nested.flat()
}

export async function runSourceCheck({
  label,
  pattern,
  problemsIn,
  groups = ['apps', 'packages'],
}) {
  const problems = []
  for (const group of groups) {
    for (const name of await readdir(group)) {
      if (name.endsWith('-api')) continue
      for (const file of await sourceFiles(
        path.join(group, name, 'src'),
        pattern,
      )) {
        problems.push(...problemsIn(file, await readFile(file, 'utf8')))
      }
    }
  }
  if (problems.length > 0) {
    console.error(problems.join('\n'))
    process.exit(1)
  }
  console.log(`ok ${label}`)
}

export function matchProblems(file, source, rules) {
  return rules.flatMap(([pattern, message]) =>
    [...source.matchAll(pattern)].map((match) => {
      const line = source.slice(0, match.index).split('\n').length
      return `${file}:${line}: ${message}`
    }),
  )
}
