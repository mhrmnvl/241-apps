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

  it('ignores a code that is only an inherited property', () => {
    expect(fail(409, 'Nomor sudah dipakai.', 'toString')).toBe(
      'Nomor sudah dipakai.',
    )
  })

  it('shows an Indonesian message from the server', () => {
    expect(fail(422, ' Tanggal wajib diisi. ')).toBe('Tanggal wajib diisi.')
  })

  it('joins several messages and drops empty ones', () => {
    expect(fail(400, ['Nama wajib diisi', ' ', 'NIS wajib diisi'])).toBe(
      'Nama wajib diisi, NIS wajib diisi',
    )
  })

  it.each([
    'Bad Request',
    'conflict',
    'Not Found',
    'Unprocessable Entity',
    'Request failed with status 409',
  ])('falls back when the server only says %s', (text) => {
    expect(fail(409, text)).toBe('Gagal menyimpan.')
  })

  it('translates a known English message', () => {
    expect(fail(404, 'Announcement not found')).toBe(
      'Data pengumuman tidak ditemukan.',
    )
  })

  it('keeps the shared session and access messages', () => {
    expect(fail(401, 'Token salah')).toBe(
      'Sesi Anda telah berakhir. Silakan login kembali.',
    )
    expect(fail(403, 'Tidak boleh')).toBe(
      'Anda tidak memiliki izin untuk melakukan aksi ini.',
    )
  })

  it('keeps the shared rate limit, size and server messages', () => {
    expect(fail(429, 'Too Many Requests')).toBe(
      'Terlalu banyak permintaan. Silakan tunggu beberapa saat.',
    )
    expect(fail(413, 'Payload Too Large')).toBe('Ukuran file terlalu besar.')
    expect(fail(500, 'select * from users')).not.toContain('select')
  })

  it('falls back for anything that is not a service error', () => {
    expect(read(new Error('boom'), 'Gagal menyimpan.')).toBe('Gagal menyimpan.')
    expect(read(null, 'Gagal menyimpan.')).toBe('Gagal menyimpan.')
  })
})
