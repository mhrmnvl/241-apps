import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
  ExternalSelectColumnOptions,
} from '@mts241alikhlash/ui'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { ActionCell, createExternalSelectColumn } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { useCalendarFormat } from '../composables/useCalendarFormat'
import type { CalendarColumnActions, CalendarEventData } from '../types'

const { formatHourRange } = useCalendarFormat()

export interface CreateCalendarColumnsOptions {
  actions: CalendarColumnActions
  selection?: ExternalSelectColumnOptions<CalendarEventData>
}

export function createCalendarColumns(
  options: CreateCalendarColumnsOptions,
): DataTableColumnDef<CalendarEventData>[] {
  const { actions, selection } = options
  const columns: DataTableColumnDef<CalendarEventData>[] = []

  if ((actions.canDelete || actions.canUpdate) && selection) {
    columns.push(createExternalSelectColumn(selection))
  }

  columns.push(
    {
      id: 'title',
      accessorKey: 'title',
      header: 'Nama Agenda',
      meta: { strong: true, mobile: 'title' },
      cell: ({ row }) => h('div', { class: 'font-medium' }, row.original.title),
    },
    {
      id: 'type',
      header: 'Kategori',
      accessorFn: (row) => row.type?.name ?? '-',
      meta: { mobileLabel: 'Kategori' },
    },
    {
      id: 'startDate',
      accessorKey: 'startDate',
      header: 'Tanggal Mulai',
      meta: { mobileLabel: 'Tanggal Mulai' },
      cell: ({ row }) => h('div', formatDate(row.original.startDate)),
    },
    {
      id: 'endDate',
      accessorKey: 'endDate',
      header: 'Tanggal Selesai',
      meta: { mobileLabel: 'Tanggal Selesai' },
      cell: ({ row }) => h('div', formatDate(row.original.endDate)),
    },
    {
      id: 'hours',
      header: 'Jam',
      meta: {
        mobileLabel: 'Jam',
        mobileValue: (row: CalendarEventData) =>
          formatHourRange(row.startTime, row.endTime) ?? 'Sepanjang hari',
      },
      cell: ({ row }) => {
        const range = formatHourRange(
          row.original.startTime,
          row.original.endTime,
        )
        return h(
          'div',
          range ? {} : { class: 'text-muted-foreground' },
          range ?? 'Sepanjang hari',
        )
      },
    },
    {
      id: 'isPublic',
      accessorKey: 'isPublic',
      header: 'Di Situs',
      meta: { mobileLabel: 'Di Situs' },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isPublic ? 'success' : 'secondary' },
          () => (row.original.isPublic ? 'Tampil' : 'Tidak tampil'),
        ),
    },
  )

  if (actions.showActions) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      enableHiding: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        const item = row.original
        return h(ActionCell, {
          hideEdit: !actions.canUpdate,
          hideDelete: !actions.canDelete,
          deleteTitle: 'Hapus agenda kalender?',
          deleteDescription:
            'Tindakan ini tidak dapat dibatalkan. Agenda kalender ini akan dihapus secara permanen.',
          onEdit: () => actions.onEdit(item),
          onDelete: (callbacks: DeleteActionCallbacks) => {
            void actions.onDelete(item, callbacks)
          },
        })
      },
    })
  }

  return columns
}
