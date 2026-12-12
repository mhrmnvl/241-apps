import { glob, readFile } from 'node:fs/promises'
import { join } from 'node:path'
import { beforeAll, describe, expect, it } from 'vitest'

const SRC_ROOT = join(process.cwd(), 'src')
const ROLE_FIELD_CHECK = /(?:\.roles\b|\broles(?:\.value)?\??\.includes\()/
const ROLE_NAME_LITERAL =
  /['"](?:LIBRARIAN|PRINCIPAL|SUPER_ADMIN|TEACHER|OPERATOR|ADMIN)['"]/
const DIRECT_AXIOS_IMPORT =
  /from\s+['"](?:axios|@mts241alikhlash\/web-shared\/utils\/api)['"]/

describe('inventory-web architecture guardrails', () => {
  let files: { path: string; text: string }[]

  beforeAll(async () => {
    const found: { path: string; text: string }[] = []
    for await (const entry of glob('**/*.{ts,vue}', { cwd: SRC_ROOT })) {
      if (entry.includes('__tests__') || entry.endsWith('.spec.ts')) continue
      found.push({
        path: entry.replace(/\\/g, '/'),
        text: await readFile(join(SRC_ROOT, entry), 'utf8'),
      })
    }
    files = found
  }, 60_000)

  it('finds inventory-web source files', () => {
    expect(files.length).toBeGreaterThan(0)
  })

  it('never checks role names to decide UI visibility or routing', () => {
    const offenders = files
      .filter(
        (file) =>
          ROLE_FIELD_CHECK.test(file.text) || ROLE_NAME_LITERAL.test(file.text),
      )
      .map((file) => file.path)
      .sort()
    expect(offenders).toEqual([])
  })

  it('never imports axios or legacy api helper directly in src/', () => {
    const offenders = files
      .filter((file) => DIRECT_AXIOS_IMPORT.test(file.text))
      .map((file) => file.path)
      .sort()
    expect(offenders).toEqual([])
  })
})
