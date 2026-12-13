import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { createExternalSelectColumn } from '@/shared/table'
import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
  ExternalSelectColumnOptions,
} from '@/shared/table'
import { formatIndonesianDate } from '@/shared/time'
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

  if (actions.canDelete && selection) {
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
      cell: ({ row }) =>
        h('div', formatIndonesianDate(row.original.startDate, 'long')),
    },
    {
      id: 'endDate',
      accessorKey: 'endDate',
      header: 'Tanggal Selesai',
      meta: { mobileLabel: 'Tanggal Selesai' },
      cell: ({ row }) =>
        h('div', formatIndonesianDate(row.original.endDate, 'long')),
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
  )

  if (actions.showActions) {
    columns.push({
      id: 'actions',
      header: 'Opsi',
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
