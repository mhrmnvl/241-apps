import { h } from 'vue'
import { Trash2 } from '@lucide/vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type { NonWorkingDay } from '../types'

function formatDate(value: string): string {
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return value
  return date.toLocaleDateString('id-ID', {
    weekday: 'short',
    day: 'numeric',
    month: 'short',
    year: 'numeric',
  })
}

export function createNonWorkingDayColumns(
  canDelete: boolean,
  onDelete: (day: NonWorkingDay) => void,
): DataTableColumnDef<NonWorkingDay>[] {
  const columns: DataTableColumnDef<NonWorkingDay>[] = [
    {
      id: 'date',
      header: 'Tanggal',
      meta: { align: 'left' },
      cell: ({ row }) => formatDate(row.original.date),
    },
    {
      id: 'name',
      header: 'Keterangan',
      meta: { align: 'left' },
      cell: ({ row }) => row.original.name,
    },
  ]

  if (canDelete) {
    columns.push({
      id: 'actions',
      header: 'Opsi',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const day = row.original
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
