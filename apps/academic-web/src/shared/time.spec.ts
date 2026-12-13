import { describe, expect, it } from 'vitest'
import { extractHHMM, formatIndonesianDate } from './time'

describe('time helpers', () => {
  describe('extractHHMM', () => {
    it('returns HH:MM directly for HH:MM input', () => {
      expect(extractHHMM('08:00')).toBe('08:00')
    })

    it('truncates seconds from HH:MM:SS input', () => {
      expect(extractHHMM('08:00:00')).toBe('08:00')
      expect(extractHHMM('14:45:59')).toBe('14:45')
    })

    it('extracts HH:MM from ISO datetime input', () => {
      expect(extractHHMM('1970-01-01T08:30:00.000Z')).toBe('08:30')
      expect(extractHHMM('2026-08-17T13:15:00Z')).toBe('13:15')
    })

    it('returns empty string for null, undefined, empty, or invalid input', () => {
      expect(extractHHMM(null)).toBe('')
      expect(extractHHMM(undefined)).toBe('')
      expect(extractHHMM('')).toBe('')
      expect(extractHHMM('   ')).toBe('')
      expect(extractHHMM('invalid')).toBe('')
    })
  })

  describe('formatIndonesianDate', () => {
    it('formats YYYY-MM-DD in id-ID long style by default', () => {
      expect(formatIndonesianDate('2026-08-17')).toBe('17 Agustus 2026')
      expect(formatIndonesianDate('2026-08-17', 'long')).toBe('17 Agustus 2026')
    })

    it('formats YYYY-MM-DD in id-ID short style', () => {
      expect(formatIndonesianDate('2026-08-17', 'short')).toBe('17 Agu 2026')
    })

    it('formats YYYY-MM-DD in id-ID weekday style', () => {
      const formatted = formatIndonesianDate('2026-08-17', 'weekday')
      expect(formatted).toContain('Senin')
      expect(formatted).toContain('17 Agustus 2026')
    })

    it('handles ISO datetime strings without shifting date across timezones', () => {
      expect(formatIndonesianDate('2026-08-17T00:00:00.000Z')).toBe(
        '17 Agustus 2026',
      )
    })

    it('returns dash for null, undefined, empty, or invalid dates', () => {
      expect(formatIndonesianDate(null)).toBe('-')
      expect(formatIndonesianDate(undefined)).toBe('-')
      expect(formatIndonesianDate('')).toBe('-')
      expect(formatIndonesianDate('not-a-date')).toBe('-')
    })
  })
})
