import { formatTime } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Pencil } from '@lucide/vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { DAY_STATUS_LABEL } from '../labels'
import {
  hasAttendanceAnomaly,
  hasLeaveConflict,
} from '../schemas/attendanceSchemas'
import type { DailyPresenceItem, PresenceDayStatus } from '../types'
import CorrectionTrailPopover from './CorrectionTrailPopover.vue'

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

export function createAttendanceColumns(
  canUpdate: boolean,
  onCorrection: (day: DailyPresenceItem) => void,
): DataTableColumnDef<DailyPresenceItem>[] {
  return [
    {
      id: 'holder',
      header: 'Pegawai',
      meta: { align: 'left' },
      cell: ({ row }) =>
        h('div', {}, [
          h(
            'span',
            { class: 'block font-medium' },
            row.original.holder.displayName ?? '-',
          ),
          h(
            'span',
            { class: 'block text-xs text-muted-foreground' },
            row.original.holder.username,
          ),
        ]),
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
        const day = row.original
        const badges = [
          h(
            Badge,
            { variant: STATUS_VARIANT[day.status] ?? 'outline' },
            () => DAY_STATUS_LABEL[day.status] ?? day.status,
          ),
        ]
        if (hasAttendanceAnomaly(day)) {
          badges.push(
            h(Badge, { variant: 'destructive' }, () => 'Tidak Lengkap'),
          )
        }
        if (hasLeaveConflict(day)) {
          badges.push(
            h(
              Badge,
              {
                variant: 'outline',
                class: 'border-border text-muted-foreground',
              },
              () => 'Cuti Bersamaan',
            ),
          )
        }
        return h(
          'div',
          { class: 'flex flex-wrap items-center justify-center gap-1.5' },
          badges,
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
    {
      id: 'actions',
      header: 'Aksi',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const day = row.original
        const children = []
        if (day.corrected) {
          children.push(h(CorrectionTrailPopover, { recordId: day.id }))
        }
        if (canUpdate) {
          children.push(
            h(
              Button,
              {
                size: 'sm',
                variant: 'outline',
                onClick: () => onCorrection(day),
              },
              () => [
                h(Pencil, { class: 'mr-1.5 size-4' }),
                'Koreksi Kehadiran',
              ],
            ),
          )
        }
        return h(
          'div',
          { class: 'flex items-center justify-center space-x-1' },
          children,
        )
      },
    },
  ]
}
