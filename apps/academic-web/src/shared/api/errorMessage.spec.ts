import { describe, expect, it } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { extractAcademicError } from './errorMessage'

describe('extractAcademicError', () => {
  it('translates known backend academic error messages to Indonesian', () => {
    const error = new ServiceRequestError(409, {
      message: 'Academic year already exists',
    })
    expect(extractAcademicError(error, 'Gagal menyimpan.')).toBe(
      'Tahun ajaran dengan nama tersebut sudah terdaftar.',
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
