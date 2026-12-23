import { describe, expect, it } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { extractAcademicError } from './errorMessage'

describe('extractAcademicError', () => {
  it('shows why the service refused a request', () => {
    const error = new ServiceRequestError(409, {
      message: 'Tahun ajaran "2026/2027" sudah terdaftar',
    })
    expect(extractAcademicError(error, 'Gagal menyimpan.')).toBe(
      'Tahun ajaran "2026/2027" sudah terdaftar',
    )
  })

  it('joins array validation messages from ServiceRequestError', () => {
    const error = new ServiceRequestError(400, {
      message: ['Nama wajib diisi', 'Urutan minimal 1'],
    })
    expect(extractAcademicError(error, 'Gagal menyimpan.')).toBe(
      'Nama wajib diisi, Urutan minimal 1',
    )
  })

  it('returns fallback for unknown non-error values', () => {
    expect(extractAcademicError(null, 'Gagal memuat data.')).toBe(
      'Gagal memuat data.',
    )
  })
})
