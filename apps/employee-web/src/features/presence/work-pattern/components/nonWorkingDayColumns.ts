import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Trash2 } from '@lucide/vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type { Holiday } from '../types'

export function createNonWorkingDayColumns(
  canDelete: boolean,
  onDelete: (day: Holiday) => void,
): DataTableColumnDef<Holiday>[] {
  const columns: DataTableColumnDef<Holiday>[] = [
    {
      id: 'date',
      header: 'Tanggal',
      meta: { align: 'left' },
      cell: ({ row }) => formatDate(row.original.date, 'weekday'),
    },
    {
      id: 'name',
      header: 'Keterangan',
      meta: { align: 'left' },
      cell: ({ row }) => row.original.name,
    },
    {
      id: 'source',
      header: 'Berlaku Untuk',
      meta: { align: 'left' },
      cell: ({ row }) =>
        row.original.sourceCalendarId ? 'Semua (Kalender Akademik)' : 'Pegawai',
    },
  ]

  if (canDelete) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const day = row.original
        if (!day.id) return '-'
        return h(
          Button,
          {
            size: 'sm',
            variant: 'outline',
            class: 'text-destructive',
            onClick: () => onDelete(day),
          },
          () => [h(Trash2, { class: 'mr-1.5 size-4' }), 'Hapus'],
        )
      },
    })
  }

  return columns
}
