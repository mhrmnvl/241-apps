import type { TableColumn } from '@mts241alikhlash/ui'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { ArrowDownToLine, Send } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { ALBUM_STATUS_LABELS, type GalleryAlbumListItem } from '../types'

export interface AlbumColumnHandlers {
  canUpdate: boolean
  canPublish: boolean
  canDelete: boolean
  onEdit: (album: GalleryAlbumListItem) => void
  onPublish: (album: GalleryAlbumListItem) => void
  onUnpublish: (album: GalleryAlbumListItem) => void
  onDelete: (album: GalleryAlbumListItem) => Promise<void>
}

export function createAlbumColumns(
  handlers: AlbumColumnHandlers,
): TableColumn<GalleryAlbumListItem>[] {
  return [
    {
      accessorKey: 'title',
      header: 'Judul Album',
      meta: { strong: true, mobile: 'title' },
    },
    {
      accessorKey: 'eventDate',
      header: 'Tanggal Kegiatan',
      meta: { mobileLabel: 'Tanggal' },
      cell: ({ row }) => formatDate(row.original.eventDate),
    },
    {
      accessorKey: 'photoCount',
      header: 'Jumlah Foto',
      meta: { mobileLabel: 'Foto' },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, `${row.original.photoCount} foto`),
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
          () => ALBUM_STATUS_LABELS[row.original.status],
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        const album = row.original
        const items = []
        if (handlers.canPublish) {
          if (album.status === 'PUBLISHED') {
            items.push({
              label: 'Tarik ke draf',
              icon: ArrowDownToLine,
              onClick: () => handlers.onUnpublish(album),
            })
          } else {
            items.push({
              label: 'Terbitkan',
              icon: Send,
              disabled: album.photoCount === 0,
              onClick: () => handlers.onPublish(album),
            })
          }
        }
        return h(ActionCell, {
          editLabel: 'Ubah',
          deleteLabel: 'Hapus',
          hideEdit: !handlers.canUpdate,
          hideDelete: !handlers.canDelete,
          deleteTitle: `Hapus album "${album.title}"?`,
          deleteDescription: 'Semua foto di dalam album ini juga akan dilepas.',
          items,
          onEdit: () => handlers.onEdit(album),
          onDelete: async ({
            closeAlert,
            setLoading,
          }: {
            closeAlert: () => void
            setLoading: (state: boolean) => void
          }) => {
            setLoading(true)
            try {
              await handlers.onDelete(album)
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
