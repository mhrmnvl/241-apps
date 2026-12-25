import { glob, readFile } from 'node:fs/promises'
import { join } from 'node:path'
import { beforeAll, describe, expect, it } from 'vitest'

const SRC_ROOT = join(process.cwd(), 'src')
const ROLE_FIELD_CHECK = /(?:\.roles\b|\broles(?:\.value)?\??\.includes\()/
const ROLE_NAME_LITERAL =
  /['"](?:LIBRARIAN|PRINCIPAL|SUPER_ADMIN|TEACHER|OPERATOR|ADMIN|STAFF|EMPLOYEE_ADMIN|FINANCE_ADMIN)['"]/
const FORBIDDEN_IMPORTS =
  /from\s+['"](?:axios|vee-validate|vue-i18n|@unovis\/ts|@mts241alikhlash\/reference-data|@mts241alikhlash\/web-shared\/utils\/api)['"]/
const NATIVE_DIALOGS = /\b(?:window\.)?(?:confirm|prompt|alert)\s*\(/

describe('employee-web architecture guardrails', () => {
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

  it('finds employee-web source files', () => {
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

  it('never imports forbidden legacy libraries in src/', () => {
    const offenders = files
      .filter((file) => FORBIDDEN_IMPORTS.test(file.text))
      .map((file) => file.path)
      .sort()
    expect(offenders).toEqual([])
  })

  it('never calls native confirm, prompt, or alert dialogs in src/', () => {
    const offenders = files
      .filter((file) => NATIVE_DIALOGS.test(file.text))
      .map((file) => file.path)
      .sort()
    expect(offenders).toEqual([])
  })
})
