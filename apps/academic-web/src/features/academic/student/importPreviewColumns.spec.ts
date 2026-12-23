import { getFieldErrorDetail } from '@mts241alikhlash/platform/import-preview'
import { describe, expect, it } from 'vitest'
import { studentImportColumns } from './importPreviewColumns'

const REFUSALS = {
  nis: 'NIS "001" sudah terdaftar',
  nisn: 'NISN "002" ganda di berkas ini (baris 2)',
  nik: 'NIK "3205" sudah terdaftar pada akun lain',
  name: 'Nama wajib diisi',
  gender: 'Jenis kelamin harus Laki-laki atau Perempuan',
  birthPlace: 'Tempat lahir wajib diisi',
  birthDate: 'Tanggal lahir tidak valid',
  email: 'Email tidak valid',
  phone: 'Nomor telepon hanya boleh berisi angka atau +',
  grade: 'Tingkat 9 tidak ditemukan',
  classroomCode: 'Kelas dengan kode "IX-Z" tidak ditemukan',
}

describe('studentImportColumns', () => {
  it.each(Object.entries(REFUSALS))(
    'shows a refusal of %s in its own column only',
    (key, refusal) => {
      const shown = studentImportColumns.filter((column) =>
        getFieldErrorDetail(column.errorAliases ?? [column.key], refusal),
      )
      expect(shown.map((column) => column.key)).toEqual([key])
    },
  )

  it('covers every column', () => {
    expect(studentImportColumns.map((column) => column.key).sort()).toEqual(
      Object.keys(REFUSALS).sort(),
    )
  })
})
