import { glob, readFile } from 'node:fs/promises'
import { join } from 'node:path'
import { beforeAll, describe, expect, it } from 'vitest'

const SRC_ROOT = join(process.cwd(), 'src')
const ROLE_FIELD_CHECK = /(?:\.roles\b|\broles(?:\.value)?\??\.includes\()/
const ROLE_NAME_LITERAL =
  /['"](?:SUPER_ADMIN|ADMIN|PRINCIPAL|TEACHER|OPERATOR|LIBRARIAN|STUDENT)['"]/
const FORBIDDEN_IMPORT =
  /(?:from\s+|import\s*\(\s*)['"](?:axios|@mts241alikhlash\/web-shared\/utils\/api|vee-validate|vue-i18n|date-fns)['"]/
const WINDOW_CONFIRM = /\bwindow\.confirm\s*\(/

describe('academic-web architecture guardrails', () => {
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

  it('finds academic-web source files', () => {
    expect(files.length).toBeGreaterThan(0)
  })

  it('never checks role names or auth user roles in src/', () => {
    const offenders = files
      .filter(
        (file) =>
          ROLE_FIELD_CHECK.test(file.text) || ROLE_NAME_LITERAL.test(file.text),
      )
      .map((file) => file.path)
      .sort()
    expect(offenders).toEqual([])
  })

  it('never imports forbidden legacy libraries in src/', () => {
    const offenders = files
      .filter((file) => FORBIDDEN_IMPORT.test(file.text))
      .map((file) => file.path)
      .sort()
    expect(offenders).toEqual([])
  })

  it('never calls window.confirm in src/', () => {
    const offenders = files
      .filter((file) => WINDOW_CONFIRM.test(file.text))
      .map((file) => file.path)
      .sort()
    expect(offenders).toEqual([])
  })
})
