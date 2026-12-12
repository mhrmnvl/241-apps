import { describe, expect, it } from 'vitest'
import { formatBytes, formatDateTimeWib } from './format'

describe('admin format helpers', () => {
  it('formats ISO timestamps in Asia/Jakarta WIB and returns dash for empty or invalid values', () => {
    expect(formatDateTimeWib(null)).toBe('-')
    expect(formatDateTimeWib(undefined)).toBe('-')
    expect(formatDateTimeWib('not-a-date')).toBe('-')
    const formatted = formatDateTimeWib('2026-05-10T01:30:00Z')
    expect(formatted).toContain('2026')
    expect(formatted).toContain('08')
    expect(formatted).toContain('30')
    expect(formatted).toContain('WIB')
  })

  it('formats byte sizes cleanly', () => {
    expect(formatBytes(0)).toBe('0 B')
    expect(formatBytes(1024)).toBe('1 KB')
    expect(formatBytes(1536)).toBe('1.5 KB')
    expect(formatBytes(1048576)).toBe('1 MB')
  })
})
