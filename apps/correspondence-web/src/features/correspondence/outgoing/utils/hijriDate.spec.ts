import { describe, expect, it } from 'vitest'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { dateInputOrToday, letterHijriDate } from './hijriDate'

describe('hijriDate', () => {
  it('leaves the letter date blank when there is no valid date', () => {
    expect(letterHijriDate('2026-11-19')).toBe('9 Jumadil Akhir 1448 H')
    expect(letterHijriDate('')).toBe('')
    expect(letterHijriDate('invalid-date')).toBe('')
  })

  it('falls back to today in WIB for a missing input date', () => {
    expect(dateInputOrToday('2026-11-19T00:00:00.000Z')).toBe('2026-11-19')
    expect(dateInputOrToday(null)).toBe(todayWib())
  })
})
