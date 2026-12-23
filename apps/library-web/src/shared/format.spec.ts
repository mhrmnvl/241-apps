import { describe, expect, it } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { extractLibraryError } from './format'

describe('library shared formatters and error translator', () => {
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

  it('translates 401 and 403 statuses into Indonesian', () => {
    const forbidden = new ServiceRequestError(403, {})
    expect(extractLibraryError(forbidden, 'fallback')).toContain('izin')

    const unauthorized = new ServiceRequestError(401, {
      message: 'Unauthorized',
    })
    expect(extractLibraryError(unauthorized, 'fallback')).toContain(
      'login kembali',
    )
  })
})
