import { GENDER_LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import type { ImportColumnDescriptor } from '@mts241alikhlash/platform/import-preview'

export const studentImportColumns: ImportColumnDescriptor[] = [
  { key: 'nis', header: 'NIS', align: 'center' },
  { key: 'nisn', header: 'NISN', align: 'center' },
  {
    key: 'name',
    header: 'Nama',
    align: 'left',
  },
  { key: 'nik', header: 'NIK', align: 'center' },
  {
    key: 'gender',
    header: 'Jenis Kelamin',
    align: 'left',
    valueMap: GENDER_LABELS,
  },
  {
    key: 'birthPlace',
    header: 'Tempat Lahir',
    align: 'left',
  },
  {
    key: 'birthDate',
    header: 'Tanggal Lahir',
    align: 'center',
  },
  { key: 'email', header: 'Email', align: 'left' },
  {
    key: 'phone',
    header: 'No. Telepon',
    align: 'center',
  },
  {
    key: 'grade',
    header: 'Tingkat',
    align: 'center',
  },
  {
    key: 'classroomCode',
    header: 'Kelas',
    align: 'center',
  },
]
