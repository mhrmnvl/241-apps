import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { formatEntityName } from '@mts241alikhlash/web-shared/utils/utils'
import type { ClassroomEnrollment } from '../types'

const STATUS_LABELS: Record<string, string> = {
  ACTIVE: 'Aktif',
  PROMOTED: 'Naik Kelas',
  REPEATED: 'Tinggal Kelas',
  TRANSFERRED: 'Pindah',
  DROPPED: 'Dikeluarkan',
  GRADUATED: 'Lulus',
}

export const baseEnrollmentColumns: DataTableColumnDef<ClassroomEnrollment>[] =
  [
    {
      id: 'nis',
      header: 'NIS',
      meta: { align: 'center' },
      accessorFn: (row) => row.student?.nis ?? '-',
    },
    {
      id: 'name',
      header: 'Nama Siswa',
      meta: { align: 'left' },
      accessorFn: (row) => row.student?.user?.profile?.name ?? '-',
      cell: ({ row }) => {
        const name = row.original.student?.user?.profile?.name
        return name ? formatEntityName(name) : '-'
      },
    },
    {
      id: 'status',
      header: 'Status',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const status = row.original.status
        return h(
          Badge,
          { variant: status === 'ACTIVE' ? 'default' : 'secondary' },
          () => STATUS_LABELS[status] ?? status,
        )
      },
    },
  ]

export const selectEnrollmentColumn: DataTableColumnDef<ClassroomEnrollment> = {
  id: 'select',
  header: ({ table }) =>
    h(Checkbox, {
      modelValue:
        table.getIsAllPageRowsSelected() ||
        (table.getIsSomePageRowsSelected() && 'indeterminate'),
      'onUpdate:modelValue': (value: boolean | 'indeterminate') =>
        table.toggleAllPageRowsSelected(value === true),
      ariaLabel: 'Pilih semua',
    }),
  cell: ({ row }) =>
    h(Checkbox, {
      modelValue: row.getIsSelected(),
      'onUpdate:modelValue': (value: boolean | 'indeterminate') =>
        row.toggleSelected(value === true),
      ariaLabel: 'Pilih baris',
    }),
  enableSorting: false,
  enableHiding: false,
}
