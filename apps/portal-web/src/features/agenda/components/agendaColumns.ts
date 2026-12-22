import type { TableColumn } from '@mts241alikhlash/ui'
import { formatDateTimeRange } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { ArrowDownToLine, Send } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { AGENDA_STATUS_LABELS, type AgendaAdmin } from '../types'

export interface AgendaColumnHandlers {
  canUpdate: boolean
  canPublish: boolean
  canDelete: boolean
  onEdit: (agenda: AgendaAdmin) => void
  onPublish: (agenda: AgendaAdmin) => void
  onUnpublish: (agenda: AgendaAdmin) => void
  onDelete: (agenda: AgendaAdmin) => Promise<void>
}

export function createAgendaColumns(
  handlers: AgendaColumnHandlers,
): TableColumn<AgendaAdmin>[] {
  return [
    {
      accessorKey: 'title',
      header: 'Judul Agenda',
      meta: { strong: true, mobile: 'title' },
    },
    {
      id: 'schedule',
      header: 'Waktu (WIB)',
      meta: { mobileLabel: 'Waktu' },
      cell: ({ row }) =>
        formatDateTimeRange(
          row.original.startTime,
          row.original.endTime,
          'weekdayLong',
        ),
    },
    {
      accessorKey: 'location',
      header: 'Lokasi',
      meta: { mobileLabel: 'Lokasi' },
    },
    {
      accessorKey: 'status',
      header: 'Status',
      meta: { mobileLabel: 'Status' },
      cell: ({ row }) =>
        h(
          Badge,
          {
            variant:
              row.original.status === 'PUBLISHED' ? 'default' : 'secondary',
          },
          () => AGENDA_STATUS_LABELS[row.original.status],
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        const agenda = row.original
        const items = []
        if (handlers.canPublish) {
          if (agenda.status === 'PUBLISHED') {
            items.push({
              label: 'Tarik ke draf',
              icon: ArrowDownToLine,
              onClick: () => handlers.onUnpublish(agenda),
            })
          } else {
            items.push({
              label: 'Terbitkan',
              icon: Send,
              onClick: () => handlers.onPublish(agenda),
            })
          }
        }
        return h(ActionCell, {
          editLabel: 'Ubah',
          deleteLabel: 'Hapus',
          hideEdit: !handlers.canUpdate,
          hideDelete: !handlers.canDelete,
          deleteTitle: `Hapus agenda "${agenda.title}"?`,
          deleteDescription: 'Agenda yang dihapus tidak akan tampil di portal.',
          items,
          onEdit: () => handlers.onEdit(agenda),
          onDelete: async ({
            closeAlert,
            setLoading,
          }: {
            closeAlert: () => void
            setLoading: (state: boolean) => void
          }) => {
            setLoading(true)
            try {
              await handlers.onDelete(agenda)
              setLoading(false)
              closeAlert()
            } catch {
              setLoading(false)
            }
          },
        })
      },
    },
  ]
}
