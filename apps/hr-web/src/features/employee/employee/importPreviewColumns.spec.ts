import { getFieldErrorDetail } from '@mts241alikhlash/platform/import-preview'
import { describe, expect, it } from 'vitest'
import { employeeImportColumns } from './importPreviewColumns'

const REFUSALS = {
  nik: 'NIK "3205" sudah terdaftar pada akun lain',
  nip: 'NIP maksimal 20 karakter',
  nuptk: 'NUPTK "12" ganda di berkas ini (baris 2)',
  name: 'Nama wajib diisi',
  gender: 'Jenis kelamin harus Laki-laki atau Perempuan',
  birthPlace: 'Tempat lahir wajib diisi',
  birthDate: 'Tanggal lahir tidak valid',
  email: 'Email tidak valid',
  phone: 'Nomor telepon hanya boleh berisi angka atau +',
  employmentTypeCode: 'Status kepegawaian dengan kode "X" tidak ditemukan',
}

describe('employeeImportColumns', () => {
  it.each(Object.entries(REFUSALS))(
    'shows a refusal of %s in its own column only',
    (key, refusal) => {
      const shown = employeeImportColumns.filter((column) =>
        getFieldErrorDetail(column.errorAliases ?? [column.key], refusal),
      )
      expect(shown.map((column) => column.key)).toEqual([key])
    },
  )

  it('covers every column', () => {
    expect(employeeImportColumns.map((column) => column.key).sort()).toEqual(
      Object.keys(REFUSALS).sort(),
    )
  })
})
