import { describe, expect, it } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import {
  errorStatus,
  extractAdmissionBlobError,
  extractAdmissionError,
} from './error'

describe('extractAdmissionError', () => {
  it('returns Indonesian backend validation messages for 400/404/409', () => {
    const err = new ServiceRequestError(400, {
      message: 'Gelombang pendaftaran tidak aktif.',
    })
    expect(extractAdmissionError(err, 'Gagal menyimpan.')).toBe(
      'Gelombang pendaftaran tidak aktif.',
    )
  })

  it('translates 429 rate-limit errors clearly', () => {
    const err = new ServiceRequestError(429, {
      message: 'Too Many Requests',
    })
    expect(extractAdmissionError(err, 'Gagal mendaftar.')).toContain(
      'Terlalu banyak permintaan',
    )
    expect(errorStatus(err)).toBe(429)
  })

  it('joins an array and falls back on a generic English status text', () => {
    const arrErr = new ServiceRequestError(400, {
      message: ['Nama wajib diisi', 'NIK wajib diisi'],
    })
    expect(extractAdmissionError(arrErr, 'Data tidak valid.')).toBe(
      'Nama wajib diisi, NIK wajib diisi',
    )

    const genericConflict = new ServiceRequestError(409, {
      message: 'Conflict',
    })
    expect(extractAdmissionError(genericConflict, 'Gagal.')).toBe('Gagal.')
  })

  it('extracts JSON message from Blob error bodies', async () => {
    const blob = new Blob(
      [JSON.stringify({ message: 'Berkas tidak ditemukan di penyimpanan.' })],
      { type: 'application/json' },
    )
    const err = new ServiceRequestError(404, {})
    Object.assign(err.response, { data: blob })

    await expect(
      extractAdmissionBlobError(err, 'Gagal memuat berkas.'),
    ).resolves.toBe('Berkas tidak ditemukan di penyimpanan.')
  })
})
