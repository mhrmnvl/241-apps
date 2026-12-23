import { describe, expect, it } from 'vitest'
import { formatRomanMonth, formatTimeWib, weekdayOrEmpty } from './format'

describe('counseling shared formatters', () => {
  it('adds WIB to clock times and keeps free text', () => {
    expect(formatTimeWib('07:15')).toBe('07.15 WIB')
    expect(formatTimeWib('Bada Zuhur')).toBe('Bada Zuhur WIB')
    expect(formatTimeWib('09.00 WIB')).toBe('09.00 WIB')
    expect(formatTimeWib('')).toBe('-')
  })

  it('leaves the weekday blank without a valid date', () => {
    expect(weekdayOrEmpty('2026-12-22')).toBe('Selasa')
    expect(weekdayOrEmpty('')).toBe('')
  })

  it('converts months 1..12 to Roman numerals', () => {
    expect(formatRomanMonth('2026-08-15')).toBe('VIII')
    expect(formatRomanMonth(null)).toBe('-')
  })
})
