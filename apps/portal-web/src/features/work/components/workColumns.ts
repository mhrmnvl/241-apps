import type { TableColumn } from '@mts241alikhlash/ui'
import { WORK_KIND_LABELS } from '../kinds'
import type { WorkAdmin } from '../types'

export const workColumns: TableColumn<WorkAdmin>[] = [
  {
    accessorKey: 'title',
    header: 'Judul',
    meta: { strong: true, mobile: 'title' },
  },
  {
    accessorKey: 'kind',
    header: 'Jenis',
    meta: { mobileLabel: 'Jenis' },
    cell: ({ row }) => WORK_KIND_LABELS[row.original.kind],
  },
  {
    accessorKey: 'studentName',
    header: 'Nama Siswa',
    meta: { mobileLabel: 'Nama siswa' },
  },
  {
    accessorKey: 'className',
    header: 'Kelas',
    meta: { mobileLabel: 'Kelas' },
  },
]
