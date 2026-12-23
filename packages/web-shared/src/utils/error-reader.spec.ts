import { describe, expect, it } from 'vitest'
import { createErrorReader } from './error-reader'
import { ServiceRequestError } from './request-error'

const read = createErrorReader({ CODE_EXISTS: 'Kode sudah digunakan.' })
const fail = (status: number, message?: string | string[], code?: string) =>
  read(new ServiceRequestError(status, { message, code }), 'Gagal menyimpan.')

describe('createErrorReader', () => {
  it('uses the message of a known code from the error or its body', () => {
    expect(fail(409, 'raw', 'CODE_EXISTS')).toBe('Kode sudah digunakan.')
    expect(
      read(
        { response: { status: 409, data: { code: 'CODE_EXISTS' } } },
        'Gagal menyimpan.',
      ),
    ).toBe('Kode sudah digunakan.')
  })

  it('uses the sentence of the catalog with the values of the body', () => {
    const body = {
      code: 'FILE_TOO_LARGE',
      message: 'File too large',
      data: { maxMb: 5 },
    }
    expect(read(new ServiceRequestError(413, body), 'Gagal.')).toBe(
      'Ukuran berkas melebihi batas 5 MB.',
    )
  })

  it('ignores a code that is only an inherited property', () => {
    expect(fail(409, 'Nomor sudah dipakai.', 'toString')).toBe(
      'Nomor sudah dipakai.',
    )
  })

  it.each([400, 403, 404, 409, 413, 422, 429])(
    'shows the sentence of the service for a %i',
    (status) => {
      expect(fail(status, ' Kelas VII-A sudah dikunci. ')).toBe(
        'Kelas VII-A sudah dikunci.',
      )
    },
  )

  it('joins several messages and drops empty ones', () => {
    expect(fail(400, ['Nama wajib diisi', ' ', 'NIS wajib diisi'])).toBe(
      'Nama wajib diisi, NIS wajib diisi',
    )
  })

  it('keeps the shared texts for an ended session and a server fault', () => {
    expect(fail(401, 'Token salah')).toBe(
      'Sesi Anda telah berakhir. Silakan login kembali.',
    )
    expect(fail(500, 'select * from users')).toBe(
      'Terjadi kesalahan pada server. Silakan coba lagi nanti.',
    )
    expect(fail(503, 'academic down')).toBe(
      'Salah satu layanan sedang tidak berjalan, jadi data ini belum bisa ditampilkan.',
    )
  })

  it('uses the shared text of the status when the answer has no message', () => {
    expect(fail(403)).toBe('Anda tidak memiliki izin untuk melakukan aksi ini.')
    expect(fail(413)).toBe('Ukuran file terlalu besar.')
    expect(fail(429)).toBe(
      'Terlalu banyak permintaan. Silakan tunggu beberapa saat.',
    )
  })

  it('falls back for anything that is not a service error', () => {
    expect(read(new Error('boom'), 'Gagal menyimpan.')).toBe('Gagal menyimpan.')
    expect(read(null, 'Gagal menyimpan.')).toBe('Gagal menyimpan.')
  })
})
