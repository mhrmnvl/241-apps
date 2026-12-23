import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
} from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { dayShortLabel } from '../constants'
import type { TimeSlotType, TimeSlotTypeColumnActions } from '../types'

export function createTimeSlotTypeColumns(
  actions: TimeSlotTypeColumnActions,
): DataTableColumnDef<TimeSlotType>[] {
  const columns: DataTableColumnDef<TimeSlotType>[] = [
    {
      id: 'code',
      accessorKey: 'code',
      header: 'Kode',
      meta: { align: 'center' },
    },
    {
      id: 'name',
      accessorKey: 'name',
      header: 'Nama',
      meta: { align: 'left' },
    },
    {
      id: 'isLesson',
      header: 'Jenis',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isLesson ? 'secondary' : 'outline' },
          () => (row.original.isLesson ? 'Pelajaran' : 'Khusus'),
        ),
    },
    {
      id: 'defaultDurationMinutes',
      header: 'Durasi',
      meta: { align: 'center' },
      cell: ({ row }) => `${row.original.defaultDurationMinutes} menit`,
    },
    {
      id: 'days',
      header: 'Hari Berlaku',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const days = row.original.days
        if (days.length === 0) {
          return h(
            'span',
            { class: 'text-xs text-muted-foreground' },
            'Semua hari',
          )
        }
        return h(
          'div',
          { class: 'flex flex-wrap justify-center gap-1' },
          days.map((day) =>
            h(Badge, { variant: 'outline', class: 'text-xs' }, () =>
              dayShortLabel(day),
            ),
          ),
        )
      },
    },
  ]

  if (actions.showActions !== false) {
    columns.push({
      id: 'actions',
      header: 'Opsi',
      enableHiding: false,
      cell: ({ row }) => {
        const item = row.original
        return h(ActionCell, {
          hideEdit: actions.canUpdate === false,
          hideDelete: actions.canDelete === false,
          deleteTitle: 'Hapus Tipe Jam?',
          deleteDescription: `Yakin ingin menghapus tipe "${item.name}"? Tipe yang masih dipakai jam pelajaran tidak dapat dihapus.`,
          onEdit: () => actions.onEdit?.(item),
          onDelete: (callbacks: DeleteActionCallbacks) =>
            actions.onDelete?.(item, callbacks),
        })
      },
    })
  }

  return columns
}
