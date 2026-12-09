import { describe, expect, it } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { extractLibraryError, formatLibraryDate, formatRupiah } from './format'

describe('library shared formatters and error translator', () => {
  it('formats rupiah and dates cleanly', () => {
    expect(formatRupiah(15000)).toContain('15.000')
    expect(formatRupiah(null)).toBe('-')
    expect(formatLibraryDate('2026-12-08')).toContain('2026')
    expect(formatLibraryDate(null)).toBe('-')
  })

  it('translates domain error codes from ServiceRequestError', () => {
    const quotaErr = new ServiceRequestError(409, {
      code: 'LOAN_QUOTA_EXCEEDED',
      message: 'raw',
    })
    expect(extractLibraryError(quotaErr, 'fallback')).toBe(
      'Batas maksimal peminjaman aktif sudah tercapai.',
    )

    const inactiveErr = new ServiceRequestError(409, {
      code: 'BORROWER_NOT_ACTIVE',
      message: 'raw',
    })
    expect(extractLibraryError(inactiveErr, 'fallback')).toBe(
      'Hanya santri berstatus aktif yang dapat meminjam buku.',
    )

    const unknownErr = new ServiceRequestError(400, {
      message: 'Biaya kerusakan tidak boleh negatif',
    })
    expect(extractLibraryError(unknownErr, 'fallback')).toBe(
      'Biaya kerusakan tidak boleh negatif',
    )
  })

  it('translates 401/403 and English status boilerplate into Indonesian', () => {
    const forbidden = new ServiceRequestError(403, { message: 'Forbidden' })
    expect(extractLibraryError(forbidden, 'fallback')).toContain('izin')

    const unauthorized = new ServiceRequestError(401, {
      message: 'Unauthorized',
    })
    expect(extractLibraryError(unauthorized, 'fallback')).toContain(
      'login kembali',
    )

    const notFound = new ServiceRequestError(404, { message: 'Not found' })
    expect(extractLibraryError(notFound, 'fallback')).toContain(
      'tidak ditemukan',
    )
  })
})
