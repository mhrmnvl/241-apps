import type { TableColumn } from '@mts241alikhlash/ui'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Archive, ArrowDownToLine, Pin, PinOff, RotateCcw } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { CONTENT_STATUS_LABELS, type PostAdminSummary } from '../types'

export interface PostColumnHandlers {
  canUpdate: boolean
  canPublish: boolean
  canDelete: boolean
  onEdit: (post: PostAdminSummary) => void
  onPin: (post: PostAdminSummary) => void
  onUnpublish: (post: PostAdminSummary) => void
  onArchive: (post: PostAdminSummary) => void
  onDelete: (post: PostAdminSummary) => Promise<void>
  onRestore: (post: PostAdminSummary) => void
}

export function createPostColumns(
  handlers: PostColumnHandlers,
): TableColumn<PostAdminSummary>[] {
  return [
    {
      accessorKey: 'title',
      header: 'Judul',
      meta: { strong: true, mobile: 'title' },
    },
    {
      id: 'category',
      header: 'Kategori',
      meta: { mobileLabel: 'Kategori' },
      cell: ({ row }) => row.original.category?.name ?? '—',
    },
    {
      accessorKey: 'status',
      header: 'Status',
      meta: { mobileLabel: 'Status' },
      cell: ({ row }) => {
        const post = row.original
        if (post.deletedAt) {
          return h(Badge, { variant: 'destructive' }, () => 'Terhapus')
        }
        return h(
          Badge,
          { variant: post.status === 'PUBLISHED' ? 'default' : 'secondary' },
          () => CONTENT_STATUS_LABELS[post.status],
        )
      },
    },
    {
      accessorKey: 'updatedAt',
      header: 'Diperbarui',
      meta: { mobileLabel: 'Diperbarui' },
      cell: ({ row }) => formatDate(row.original.updatedAt),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        const post = row.original
        if (post.deletedAt) {
          return h(ActionCell, {
            hideEdit: true,
            hideDelete: true,
            items: handlers.canDelete
              ? [
                  {
                    label: 'Pulihkan',
                    icon: RotateCcw,
                    onClick: () => handlers.onRestore(post),
                  },
                ]
              : [],
          })
        }

        const items = []
        if (handlers.canPublish) {
          items.push({
            label: post.pinnedAt ? 'Lepas semat' : 'Sematkan',
            icon: post.pinnedAt ? PinOff : Pin,
            onClick: () => handlers.onPin(post),
          })
          if (post.status === 'PUBLISHED' || post.status === 'SCHEDULED') {
            items.push({
              label: 'Tarik ke draf',
              icon: ArrowDownToLine,
              onClick: () => handlers.onUnpublish(post),
            })
          }
          if (post.status === 'PUBLISHED') {
            items.push({
              label: 'Arsipkan',
              icon: Archive,
              onClick: () => handlers.onArchive(post),
            })
          }
        }

        return h(ActionCell, {
          editLabel: 'Ubah',
          deleteLabel: 'Hapus',
          hideEdit: !handlers.canUpdate,
          hideDelete: !handlers.canDelete,
          deleteTitle: `Hapus "${post.title}"?`,
          deleteDescription:
            'Konten akan dipindahkan ke tempat sampah dan dapat dipulihkan dalam 30 hari.',
          items,
          onEdit: () => handlers.onEdit(post),
          onDelete: async ({
            closeAlert,
            setLoading,
          }: {
            closeAlert: () => void
            setLoading: (state: boolean) => void
          }) => {
            setLoading(true)
            try {
              await handlers.onDelete(post)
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
