import { describe, expect, it } from 'vitest'
import { useCalendarFormat } from './useCalendarFormat'

describe('useCalendarFormat', () => {
  const {
    formatClock,
    formatHourRange,
    formatShortDate,
    formatLongDate,
    formatDateRange,
    formatEventType,
  } = useCalendarFormat()

  describe('formatClock', () => {
    it('extracts HH:MM from plain HH:MM, HH:MM:SS, and ISO timestamps', () => {
      expect(formatClock('08:00')).toBe('08:00')
      expect(formatClock('14:45:00')).toBe('14:45')
      expect(formatClock('1970-01-01T08:00:00.000Z')).toBe('08:00')
    })

    it('returns null for empty, null, undefined, or invalid values', () => {
      expect(formatClock(null)).toBeNull()
      expect(formatClock(undefined)).toBeNull()
      expect(formatClock('')).toBeNull()
      expect(formatClock('invalid')).toBeNull()
    })
  })

  describe('formatHourRange', () => {
    it('formats plain HH:MM range with en-dash', () => {
      expect(formatHourRange('08:00', '10:30')).toBe('08:00 – 10:30')
    })

    it('formats ISO datetime range with en-dash', () => {
      expect(
        formatHourRange('1970-01-01T08:00:00.000Z', '1970-01-01T10:30:00.000Z'),
      ).toBe('08:00 – 10:30')
    })

    it('formats HH:MM:SS range with en-dash', () => {
      expect(formatHourRange('07:30:00', '12:00:00')).toBe('07:30 – 12:00')
    })

    it('returns null when either startTime or endTime is missing', () => {
      expect(formatHourRange(null, '10:30')).toBeNull()
      expect(formatHourRange('08:00', null)).toBeNull()
      expect(formatHourRange(null, null)).toBeNull()
      expect(formatHourRange('', '')).toBeNull()
    })
  })

  describe('date formatting', () => {
    it('formats short and long Indonesian dates without timezone drift', () => {
      expect(formatShortDate('2026-08-17')).toBe('17 Agu 2026')
      expect(formatLongDate('2026-08-17')).toBe('17 Agustus 2026')
      expect(formatLongDate('2026-08-17T00:00:00.000Z')).toBe('17 Agustus 2026')
      expect(formatLongDate(null)).toBe('-')
    })

    it('formats single-day, multi-day, and missing date ranges', () => {
      expect(formatDateRange('2026-08-17', '2026-08-17')).toBe(
        '17 Agustus 2026',
      )
      expect(formatDateRange('2026-08-17', '2026-08-19')).toBe(
        '17 Agustus 2026 – 19 Agustus 2026',
      )
      expect(formatDateRange(null, null)).toBe('-')
    })
  })

  describe('formatEventType', () => {
    it('maps known enum codes and falls back to Kegiatan', () => {
      expect(formatEventType('HOLIDAY_NATIONAL')).toBe('Libur Nasional')
      expect(formatEventType('EXAM_FINAL')).toBe('ASAS')
      expect(formatEventType('UNKNOWN')).toBe('Kegiatan')
    })
  })
})
