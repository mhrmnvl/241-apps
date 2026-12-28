import type { TableColumn } from '@mts241alikhlash/ui'
import { formatDateTime } from '@mts241alikhlash/web-shared/utils/format'
import { Send } from '@lucide/vue'
import { ActionCell, confirmedDelete } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { h } from 'vue'
import type { AnnouncementDto } from '../types'

interface AnnouncementColumnCallbacks {
  canUpdate: boolean
  canDelete: boolean
  onEdit: (item: AnnouncementDto) => void
  onPublish: (item: AnnouncementDto) => void
  onDelete: (item: AnnouncementDto) => Promise<void>
}

export function buildAnnouncementColumns(
  cb: AnnouncementColumnCallbacks,
): TableColumn<AnnouncementDto>[] {
  return [
    {
      accessorKey: 'title',
      header: 'Judul',
      meta: { strong: true },
      cell: ({ row }) =>
        h('div', { class: 'space-y-0.5' }, [
          h('p', {}, row.original.title),
          h(
            'p',
            { class: 'line-clamp-1 text-xs text-muted-foreground' },
            row.original.content,
          ),
        ]),
    },
    {
      id: 'wave',
      header: 'Cakupan Gelombang',
      cell: ({ row }) => row.original.wave?.name ?? 'Semua Gelombang',
    },
    {
      id: 'isPublished',
      header: 'Status',
      meta: {
        align: 'center',
        mobileValue: (row) => (row.isPublished ? 'Terbit' : 'Draf'),
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isPublished ? 'default' : 'secondary' },
          () => (row.original.isPublished ? 'Terbit' : 'Draf'),
        ),
    },
    {
      id: 'publishedAt',
      header: 'Tanggal Terbit',
      cell: ({ row }) => formatDateTime(row.original.publishedAt),
    },
    ...(cb.canUpdate || cb.canDelete
      ? [
          {
            id: 'actions',
            header: 'Aksi',
            enableSorting: false,
            cell: ({ row }: { row: { original: AnnouncementDto } }) =>
              h('div', { class: 'flex items-center justify-end gap-1' }, [
                cb.canUpdate && !row.original.isPublished
                  ? h(
                      Button,
                      {
                        variant: 'outline',
                        size: 'sm',
                        onClick: () => cb.onPublish(row.original),
                      },
                      () => [h(Send, { class: 'size-3.5' }), 'Terbitkan'],
                    )
                  : null,
                h(ActionCell, {
                  hideEdit: !cb.canUpdate,
                  hideDelete: !cb.canDelete,
                  onEdit: () => cb.onEdit(row.original),
                  deleteTitle: 'Hapus pengumuman?',
                  deleteDescription: 'Pengumuman ini akan dihapus permanen.',
                  onDelete: confirmedDelete(() => cb.onDelete(row.original)),
                }),
              ]),
          },
        ]
      : []),
  ]
}
