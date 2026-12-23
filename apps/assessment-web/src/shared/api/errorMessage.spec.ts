import { describe, expect, it } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/request-error'
import { assessmentErrorMessage } from './errorMessage'

describe('assessmentErrorMessage', () => {
  it('shows why the service refused a score', () => {
    const message = 'Nilai ini dilindungi karena diisi manual.'
    expect(
      assessmentErrorMessage(
        new ServiceRequestError(409, { code: 'SCORE_PROTECTED', message }),
        'Gagal menyimpan.',
      ),
    ).toBe(message)
  })

  it('names an outage instead of the raw answer', () => {
    expect(
      assessmentErrorMessage(
        new ServiceRequestError(503, { message: 'academic down' }),
      ),
    ).toBe(
      'Salah satu layanan sedang tidak berjalan, jadi data ini belum bisa ditampilkan.',
    )
  })

  it('uses its own fallback for an unknown failure', () => {
    expect(assessmentErrorMessage(new Error('boom'))).toBe(
      'Terjadi kesalahan. Silakan coba lagi.',
    )
  })
})
