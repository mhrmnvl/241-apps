import { describe, expect, it } from 'vitest'
import {
  formatGregorianDate,
  formatHijriDate,
  HIJRI_MONTHS,
  toDateInputValue,
  toDateOnly,
  todayIsoDate,
  tryFormatHijriDate,
} from './hijriDate'

describe('hijriDate', () => {
  it('defines all 12 Indonesian Hijri month names matching backend policy', () => {
    expect(HIJRI_MONTHS).toHaveLength(12)
    expect(HIJRI_MONTHS[0]).toBe('Muharram')
    expect(HIJRI_MONTHS[8]).toBe('Ramadhan')
    expect(HIJRI_MONTHS[11]).toBe('Dzulhijjah')
  })

  it('formats Date, ISO datetime, and bare Rust NaiveDate strings identically in UTC', () => {
    expect(formatHijriDate(new Date('2026-11-19T00:00:00Z'))).toBe(
      '9 Jumadil Akhir 1448 H',
    )
    expect(formatHijriDate('2026-11-19T00:00:00.000Z')).toBe(
      '9 Jumadil Akhir 1448 H',
    )
    expect(formatHijriDate('2026-11-19')).toBe('9 Jumadil Akhir 1448 H')
  })

  it('throws on invalid or impossible dates in formatHijriDate and returns empty string in tryFormatHijriDate', () => {
    expect(() => formatHijriDate('invalid-date')).toThrow(RangeError)
    expect(() => formatHijriDate('2026-02-30')).toThrow(RangeError)
    expect(tryFormatHijriDate('invalid-date')).toBe('')
    expect(tryFormatHijriDate('')).toBe('')
    expect(tryFormatHijriDate('2026-11-19')).toBe('9 Jumadil Akhir 1448 H')
  })

  it('formats Gregorian date in Indonesian month format for both NaiveDate and ISO strings', () => {
    expect(formatGregorianDate('2026-12-07')).toBe('7 Desember 2026')
    expect(formatGregorianDate('2026-11-19T00:00:00.000Z')).toBe(
      '19 November 2026',
    )
    expect(formatGregorianDate('')).toBe('')
    expect(formatGregorianDate('invalid-date')).toBe('')
  })

  it('extracts date-only YYYY-MM-DD strings and provides Jakarta todayIsoDate', () => {
    expect(todayIsoDate()).toMatch(/^\d{4}-\d{2}-\d{2}$/)
    expect(toDateOnly('2026-11-19')).toBe('2026-11-19')
    expect(toDateOnly('2026-11-19T14:25:00.000Z')).toBe('2026-11-19')
    expect(toDateOnly('  2026-11-19  ')).toBe('2026-11-19')
    expect(toDateOnly('')).toBe('')
    expect(toDateOnly('not-a-date')).toBe('')
    expect(toDateInputValue('2026-11-19T00:00:00.000Z')).toBe('2026-11-19')
    expect(toDateInputValue(null)).toBe(todayIsoDate())
  })
})
