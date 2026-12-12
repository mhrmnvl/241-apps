import { glob, readFile } from 'node:fs/promises'
import { join } from 'node:path'
import { beforeAll, describe, expect, it } from 'vitest'

const SRC_ROOT = join(process.cwd(), 'src')
const DOT_ROLES_ACCESS = /\.roles\b/
const ROLE_FIELD_CHECK = /\broles(?:\.value)?\??\.includes\(/
const ROLE_NAME_LITERAL =
  /['"](?:SUPER_ADMIN|PRINCIPAL|OPERATOR|ADMIN|TEACHER|LIBRARIAN|COUNSELOR|STUDENT|EMPLOYEE|HEAD_OF_ADMINISTRATION|CURRICULUM_STAFF|STUDENT_AFFAIRS_STAFF)['"]/
const FORBIDDEN_IMPORT =
  /(?:from\s+|import\s*\(\s*)['"](?:axios|vee-validate|vue-i18n|@unovis\/ts|@mts241alikhlash\/web-shared\/utils\/api)['"]/

const ATTENDANCE_KIND_TYPE =
  /\btype\s+AttendanceKind\s*=\s*[^;\n]*['"]STUDENT['"][^\n]*/g
const ATTENDANCE_KIND_PAIR = /\bkind\s*(?::|===|!==|=)\s*['"]STUDENT['"]/g
const ATTENDANCE_KIND_RECORD =
  /\b(?:KIND_LABEL|ATTENDANCE_KINDS)\b[^=]*=\s*\{[\s\S]*?\bSTUDENT\s*:/g
const ATTENDANCE_KIND_PROP = /\bSTUDENT\s*:\s*['"][^'"]*daftar hadir[^'"]*['"]/g

export function stripAttendanceKindLiteral(text: string): string {
  return text
    .replace(ATTENDANCE_KIND_TYPE, '')
    .replace(ATTENDANCE_KIND_PAIR, 'kind: ""')
    .replace(ATTENDANCE_KIND_RECORD, '')
    .replace(ATTENDANCE_KIND_PROP, 'STUDENT_KIND: ""')
}

describe('exam-web architecture guardrails', () => {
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

  it('finds exam-web source files', () => {
    expect(files.length).toBeGreaterThan(0)
  })

  it('never checks role names or .roles to decide UI visibility or routing', () => {
    const offenders = files
      .filter((file) => {
        const sanitized = stripAttendanceKindLiteral(file.text)
        return (
          DOT_ROLES_ACCESS.test(sanitized) ||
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

  it('catches role branching while allowing AttendanceKind API enum checks', () => {
    const roleCheck = `const isStudent = roles.value.includes('STUDENT')`
    const roleLiteral = `const ok = role === 'STUDENT'`
    const permissionCheck = `const canRead = can('exam-events.read')`
    const attendancePair = `attendanceFileApi.upload(eventId, kind = 'STUDENT')`
    const attendanceMap = `const KIND_LABEL: Record<AttendanceKind, string> = { STUDENT: 'daftar hadir peserta' }`

    expect(ROLE_FIELD_CHECK.test(stripAttendanceKindLiteral(roleCheck))).toBe(
      true,
    )
    expect(
      ROLE_NAME_LITERAL.test(stripAttendanceKindLiteral(roleLiteral)),
    ).toBe(true)
    expect(
      ROLE_NAME_LITERAL.test(stripAttendanceKindLiteral(permissionCheck)),
    ).toBe(false)
    expect(
      ROLE_NAME_LITERAL.test(stripAttendanceKindLiteral(attendancePair)),
    ).toBe(false)
    expect(
      ROLE_NAME_LITERAL.test(stripAttendanceKindLiteral(attendanceMap)),
    ).toBe(false)
  })
})
