import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { DAY_STATUS_LABEL, DAY_STATUS_VARIANTS } from '../labels'
import type { DailyPresence } from '../types'

export const myAttendanceColumns: DataTableColumnDef<DailyPresence>[] = [
  {
    id: 'date',
    header: 'Tanggal',
    meta: { align: 'left' },
    cell: ({ row }) => formatDate(row.original.date, 'weekday'),
    accessorFn: (row) => row.date,
  },
  {
    id: 'checkInAt',
    header: 'Masuk',
    meta: { align: 'center' },
    cell: ({ row }) => formatTime(row.original.checkInAt),
  },
  {
    id: 'checkOutAt',
    header: 'Pulang',
    meta: { align: 'center' },
    cell: ({ row }) => formatTime(row.original.checkOutAt),
  },
  {
    id: 'status',
    header: 'Status',
    meta: { align: 'center' },
    cell: ({ row }) => {
      const status = row.original.status
      return h(
        Badge,
        { variant: DAY_STATUS_VARIANTS[status] },
        () => DAY_STATUS_LABEL[status] ?? status,
      )
    },
  },
  {
    id: 'lateMinutes',
    header: 'Terlambat',
    meta: { align: 'center' },
    cell: ({ row }) =>
      row.original.lateMinutes > 0 ? `${row.original.lateMinutes} mnt` : '-',
  },
]
