import { GENDER_LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import type { ImportColumnDescriptor } from '@mts241alikhlash/platform/import-preview'

export const studentImportColumns: ImportColumnDescriptor[] = [
  { key: 'nis', header: 'NIS', align: 'center' },
  { key: 'nisn', header: 'NISN', align: 'center' },
  {
    key: 'name',
    header: 'Nama',
    align: 'left',
    errorAliases: ['name', 'nama'],
  },
  { key: 'nik', header: 'NIK', align: 'center' },
  {
    key: 'gender',
    header: 'Jenis Kelamin',
    align: 'left',
    errorAliases: ['gender', 'jenis kelamin'],
    valueMap: GENDER_LABELS,
  },
  {
    key: 'birthPlace',
    header: 'Tempat Lahir',
    align: 'left',
    errorAliases: ['birthPlace', 'tempat lahir'],
  },
  {
    key: 'birthDate',
    header: 'Tanggal Lahir',
    align: 'center',
    errorAliases: ['birthDate', 'tanggal lahir'],
  },
  { key: 'email', header: 'Email', align: 'left' },
  {
    key: 'phone',
    header: 'No. Telepon',
    align: 'center',
    errorAliases: ['phone', 'telepon', 'nomor telepon'],
  },
  {
    key: 'grade',
    header: 'Tingkat',
    align: 'center',
    errorAliases: ['grade', 'tingkat'],
  },
  {
    key: 'classroomCode',
    header: 'Kelas',
    align: 'center',
    errorAliases: ['kelas'],
  },
]
