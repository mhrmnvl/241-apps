import type { TableColumn } from '@mts241alikhlash/ui'
import { formatDateTimeRange } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Archive, ArrowDownToLine, RotateCcw, Send } from '@lucide/vue'
import { ActionCell, confirmedDelete } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { PUBLISH_STATUS_LABELS } from '@/shared/publishStatus'
import type { AgendaAdmin } from '../types'

export interface AgendaColumnHandlers {
  canUpdate: boolean
  canPublish: boolean
  canDelete: boolean
  onEdit: (agenda: AgendaAdmin) => void
  onPublish: (agenda: AgendaAdmin) => void
  onUnpublish: (agenda: AgendaAdmin) => void
  onArchive: (agenda: AgendaAdmin) => void
  onRestore: (agenda: AgendaAdmin) => void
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
        row.original.deletedAt
          ? h(Badge, { variant: 'destructive' }, () => 'Terhapus')
          : h(
              Badge,
              {
                variant:
                  row.original.status === 'PUBLISHED' ? 'default' : 'secondary',
              },
              () => PUBLISH_STATUS_LABELS[row.original.status],
            ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        const agenda = row.original
        if (agenda.deletedAt) {
          return h(ActionCell, {
            hideEdit: true,
            hideDelete: true,
            items: handlers.canDelete
              ? [
                  {
                    label: 'Pulihkan',
                    icon: RotateCcw,
                    onClick: () => handlers.onRestore(agenda),
                  },
                ]
              : [],
          })
        }

        const items = []
        if (handlers.canPublish) {
          if (agenda.status === 'PUBLISHED') {
            items.push({
              label: 'Tarik ke draf',
              icon: ArrowDownToLine,
              onClick: () => handlers.onUnpublish(agenda),
            })
            items.push({
              label: 'Arsipkan',
              icon: Archive,
              onClick: () => handlers.onArchive(agenda),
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
          deleteDescription:
            'Agenda tidak lagi tampil di portal dan dapat dipulihkan dari tempat sampah.',
          items,
          onEdit: () => handlers.onEdit(agenda),
          onDelete: confirmedDelete(() => handlers.onDelete(agenda)),
        })
      },
    },
  ]
}
