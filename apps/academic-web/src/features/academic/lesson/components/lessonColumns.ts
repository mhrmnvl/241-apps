import { ActiveBadge, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { CalendarDays } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { formatEntityName } from '@mts241alikhlash/web-shared/utils/utils'
import type { LessonClassItem, LessonColumnActions } from '../types'

export function createLessonColumns(
  actions: LessonColumnActions,
): DataTableColumnDef<LessonClassItem>[] {
  return [
    {
      id: 'code',
      accessorKey: 'code',
      header: 'Kode Kelas',
      meta: { align: 'center' },
      cell: ({ row }) => formatEntityName(row.original.code),
    },
    {
      id: 'status',
      header: 'Status',
      meta: { align: 'center' },
      cell: ({ row }) => h(ActiveBadge, { isActive: row.original.isActive }),
    },
    {
      id: 'actions',
      header: 'Aksi',
      cell: ({ row }) => {
        const cls = row.original
        return h(
          Button,
          {
            type: 'button',
            size: 'sm',
            variant: 'outline',
            onClick: () => actions.onManageSchedule?.(cls),
          },
          () => [h(CalendarDays, { class: 'size-4' }), 'Atur Jadwal'],
        )
      },
    },
  ]
}
