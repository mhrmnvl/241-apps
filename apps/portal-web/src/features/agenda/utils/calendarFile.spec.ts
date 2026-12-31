import { describe, expect, it } from 'vitest'
import { calendarFile } from './calendarFile'

const entry = {
  slug: 'rapat-wali',
  title: 'Rapat wali; kelas VII, VIII',
  location: 'Aula\nLantai 2',
  startTime: '2026-12-30T01:00:00Z',
  endTime: '2026-12-30T03:30:00Z',
}
const ORIGIN = 'https://example.sch.id'

describe('calendarFile', () => {
  it('writes the times in UTC and escapes text', () => {
    const lines = calendarFile([entry], ORIGIN).split('\r\n')
    expect(lines).toContain('DTSTART:20261230T010000Z')
    expect(lines).toContain('DTEND:20261230T033000Z')
    expect(lines).toContain('SUMMARY:Rapat wali\\; kelas VII\\, VIII')
    expect(lines).toContain('LOCATION:Aula\\nLantai 2')
    expect(lines).toContain(`URL:${ORIGIN}/agenda/rapat-wali`)
    expect(lines.at(-2)).toBe('END:VCALENDAR')
  })

  it('keeps every line within 75 bytes, also with long Arabic text', () => {
    const title = 'Kajian كتاب الطهارة '.repeat(12)
    const text = calendarFile([{ ...entry, title }], ORIGIN)
    const bytes = text
      .split('\r\n')
      .map((line) => new TextEncoder().encode(line).length)
    expect(Math.max(...bytes)).toBeLessThanOrEqual(75)
    expect(text.replaceAll('\r\n ', '')).toContain(`SUMMARY:${title}`)
  })

  it('puts several entries in one calendar, each with its own id', () => {
    const lines = calendarFile(
      [entry, { ...entry, slug: 'libur' }],
      ORIGIN,
    ).split('\r\n')
    const count = (line: string) => lines.filter((item) => item === line).length
    expect(count('BEGIN:VCALENDAR')).toBe(1)
    expect(count('BEGIN:VEVENT')).toBe(2)
    expect(lines).toContain('UID:rapat-wali@example.sch.id')
    expect(lines).toContain('UID:libur@example.sch.id')
  })
})
