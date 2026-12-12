import { glob, readFile } from 'node:fs/promises'
import { join } from 'node:path'
import { beforeAll, describe, expect, it } from 'vitest'

const SRC_ROOT = join(process.cwd(), 'src')
const AUTH_ROLES_ACCESS =
  /\b(?:user|authStore\.user|session|currentUser)(?:\.value)?\??\.roles\b/
const ROLE_FIELD_CHECK = /\broles(?:\.value)?\??\.includes\(/
const ROLE_NAME_LITERAL =
  /['"](?:SUPER_ADMIN|PRINCIPAL|OPERATOR|ADMIN|TEACHER|STUDENT|LIBRARIAN|COUNSELOR|HEAD_OF_ADMINISTRATION|CURRICULUM_STAFF|STUDENT_AFFAIRS_STAFF)['"]/
const FORBIDDEN_IMPORT =
  /(?:from\s+|import\s*\(\s*)['"](?:axios|vee-validate|vue-i18n|@unovis\/ts|@tanstack\/vue-table|@mts241alikhlash\/web-shared\/utils\/api)['"]/

const APP_KEY_ADMIN_LITERAL = /\bappKey\s*:\s*['"]ADMIN['"]/g

function stripAppKeyLiteral(text: string): string {
  return text.replace(APP_KEY_ADMIN_LITERAL, 'appKey: ""')
}

describe('admin-web architecture guardrails', () => {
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

  it('finds admin-web source files', () => {
    expect(files.length).toBeGreaterThan(0)
  })

  it('never checks role names or auth user roles for UI visibility or routing', () => {
    const offenders = files
      .filter((file) => {
        const sanitized = stripAppKeyLiteral(file.text)
        return (
          AUTH_ROLES_ACCESS.test(sanitized) ||
          ROLE_FIELD_CHECK.test(sanitized) ||
          ROLE_NAME_LITERAL.test(sanitized)
        )
      })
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
})
