import { GENDER_LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import type { ImportColumnDescriptor } from '@mts241alikhlash/platform/import-preview'

export const employeeImportColumns: ImportColumnDescriptor[] = [
  { key: 'nik', header: 'NIK', align: 'center' },
  { key: 'nip', header: 'NIP', align: 'center' },
  { key: 'nuptk', header: 'NUPTK', align: 'center' },
  {
    key: 'name',
    header: 'Nama',
    align: 'left',
    errorAliases: ['name', 'nama'],
  },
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
    key: 'employmentTypeCode',
    header: 'Status',
    align: 'center',
    errorAliases: ['status kepegawaian'],
  },
]
