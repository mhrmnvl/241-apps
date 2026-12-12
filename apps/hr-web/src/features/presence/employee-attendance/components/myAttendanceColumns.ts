import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { formatIndonesianDate, formatJakartaTime } from '@/shared/date'
import { DAY_STATUS_LABEL } from '../labels'
import type { DailyPresence, PresenceDayStatus } from '../types'

const STATUS_VARIANT: Record<
  PresenceDayStatus,
  'default' | 'secondary' | 'destructive' | 'outline'
> = {
  PRESENT: 'default',
  LATE: 'secondary',
  ABSENT: 'destructive',
  ON_LEAVE: 'outline',
  OFFICIAL_DUTY: 'outline',
  NOT_EXPECTED: 'outline',
}

export const myAttendanceColumns: DataTableColumnDef<DailyPresence>[] = [
  {
    id: 'date',
    header: 'Tanggal',
    meta: { align: 'left' },
    cell: ({ row }) => formatIndonesianDate(row.original.date),
    accessorFn: (row) => row.date,
  },
  {
    id: 'checkInAt',
    header: 'Masuk',
    meta: { align: 'center' },
    cell: ({ row }) => formatJakartaTime(row.original.checkInAt),
  },
  {
    id: 'checkOutAt',
    header: 'Pulang',
    meta: { align: 'center' },
    cell: ({ row }) => formatJakartaTime(row.original.checkOutAt),
  },
  {
    id: 'status',
    header: 'Status',
    meta: { align: 'center' },
    cell: ({ row }) => {
      const status = row.original.status
      return h(
        Badge,
        { variant: STATUS_VARIANT[status] ?? 'outline' },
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
