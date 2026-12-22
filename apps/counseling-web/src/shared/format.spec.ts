import { describe, expect, it } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import {
  extractCounselingError,
  formatRomanMonth,
  formatTimeWib,
  toRomanMonth,
  weekdayOrEmpty,
} from './format'

describe('counseling shared formatters and error translator', () => {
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
    expect(toRomanMonth(1)).toBe('I')
    expect(toRomanMonth(8)).toBe('VIII')
    expect(toRomanMonth(12)).toBe('XII')
    expect(toRomanMonth(0)).toBe('')
    expect(toRomanMonth(13)).toBe('')
    expect(formatRomanMonth('2026-08-15')).toBe('VIII')
    expect(formatRomanMonth(null)).toBe('-')
  })

  it('translates domain error codes and HTTP status messages into Indonesian', () => {
    const studentMissing = new ServiceRequestError(400, {
      code: 'STUDENT_NOT_FOUND',
      message: 'raw',
    })
    expect(extractCounselingError(studentMissing, 'fallback')).toBe(
      'Data santri tidak ditemukan.',
    )

    const tooLarge = new ServiceRequestError(400, {
      code: 'FILE_TOO_LARGE',
      message: 'raw',
    })
    expect(extractCounselingError(tooLarge, 'fallback')).toContain('Ukuran')

    const forbidden = new ServiceRequestError(403, { message: 'Forbidden' })
    expect(extractCounselingError(forbidden, 'fallback')).toContain('izin')

    const unauthorized = new ServiceRequestError(401, {
      message: 'Unauthorized',
    })
    expect(extractCounselingError(unauthorized, 'fallback')).toContain(
      'login kembali',
    )
  })
})
