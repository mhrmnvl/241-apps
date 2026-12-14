import { describe, expect, it } from 'vitest'
import { assessmentErrorMessage } from './errorMessage'

describe('assessmentErrorMessage', () => {
  const missingPrefixes = [
    '/homeroom/classrooms',
    '/final-scores/classrooms/c1',
    '/cocurricular-scores/classrooms',
    '/extracurricular-scores',
    '/exam-scores',
    '/exam-item-imports/titles',
    '/report-card-formats/settings',
  ]

  it.each(missingPrefixes)(
    'maps 503 outage on %s to Layanan Penilaian message',
    (url) => {
      const err = {
        config: { url },
        response: { status: 503 },
      }
      expect(assessmentErrorMessage(err, 'Gagal memuat.')).toBe(
        'Layanan Penilaian sedang tidak berjalan, jadi data ini belum bisa ditampilkan.',
      )
    },
  )

  it('falls back to standard Indonesian error handling for 400 errors', () => {
    const err = {
      response: { status: 400, data: { message: 'Validation failed' } },
    }
    expect(assessmentErrorMessage(err, 'Gagal menyimpan.')).toBe(
      'Permintaan tidak valid. Periksa kembali data yang Anda kirim.',
    )
  })
})
