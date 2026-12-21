import { readdir, readFile } from 'node:fs/promises'
import path from 'node:path'
import { expect, it } from 'vitest'

async function walkSource(dir: string): Promise<string[]> {
  const entries = await readdir(dir, { withFileTypes: true })
  const files: string[] = []
  for (const entry of entries) {
    const full = path.join(dir, entry.name)
    if (entry.isDirectory()) {
      if (entry.name === '__tests__') continue
      files.push(...(await walkSource(full)))
    } else if (entry.name.endsWith('.ts') || entry.name.endsWith('.vue')) {
      if (entry.name.endsWith('.spec.ts')) continue
      files.push(full)
    }
  }
  return files
}

it('keeps every production file in src/ at or below 220 non-empty lines', async () => {
  const root = path.resolve(import.meta.dirname, '../src')
  const files = await walkSource(root)
  const violations: string[] = []
  for (const file of files) {
    const text = await readFile(file, 'utf8')
    const count = text
      .split('\n')
      .filter((line) => line.trim().length > 0).length
    if (count > 220) violations.push(`${path.relative(root, file)}: ${count}`)
  }
  expect(violations).toEqual([])
})
