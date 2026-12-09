import { describe, expect, it } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import {
  extractCounselingError,
  formatCounselingDate,
  formatCounselingDateTime,
  formatLongDate,
  formatRomanMonth,
  formatSlashDate,
  formatTimeHm,
  nowJakartaHm,
  toRomanMonth,
} from './format'

describe('counseling shared formatters and error translator', () => {
  it('formats dd/mm/yyyy, Indonesian long dates, time, and Jakarta timestamps', () => {
    expect(formatSlashDate('2026-12-08')).toBe('08/12/2026')
    expect(formatSlashDate('2026-12-08T18:30:00Z')).toBe('09/12/2026')
    expect(formatSlashDate(null)).toBe('-')

    expect(formatLongDate('2026-12-08')).toBe('8 Desember 2026')
    expect(formatLongDate('2026-12-08T18:30:00Z')).toBe('9 Desember 2026')
    expect(formatCounselingDate('2026-08-15')).toContain('2026')
    expect(formatCounselingDateTime('2026-12-08T07:30:00Z')).toContain('WIB')
    expect(formatTimeHm('07:15:00')).toBe('07:15')
    expect(formatTimeHm('')).toBe('-')
    expect(nowJakartaHm(new Date('2026-12-08T17:05:00Z'))).toBe('00:05')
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
