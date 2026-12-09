import { glob, readFile } from 'node:fs/promises'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'

const SRC_ROOT = join(process.cwd(), 'src')
const MAX_NON_EMPTY_LINES = 220

describe('correspondence-web file size budget', () => {
  it('keeps every non-test source file at or below 220 non-empty lines', async () => {
    const offenders: string[] = []
    let scannedCount = 0
    for await (const entry of glob('**/*.{ts,vue}', { cwd: SRC_ROOT })) {
      if (entry.includes('__tests__') || entry.endsWith('.spec.ts')) continue
      scannedCount += 1
      const content = await readFile(join(SRC_ROOT, entry), 'utf8')
      const count = content
        .split('\n')
        .filter((line) => line.trim().length > 0).length
      if (count > MAX_NON_EMPTY_LINES) {
        offenders.push(`${entry.replace(/\\/g, '/')}: ${count} lines`)
      }
    }
    expect(scannedCount).toBeGreaterThan(0)
    expect(offenders.sort()).toEqual([])
  }, 30_000)
})
