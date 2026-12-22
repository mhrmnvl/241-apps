import type { TableColumn } from '@mts241alikhlash/ui'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { ArrowDownToLine, Send } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { PAGE_STATUS_LABELS, type PortalPage } from '../types'

export interface PageColumnHandlers {
  canUpdate: boolean
  canPublish: boolean
  canDelete: boolean
  onEdit: (page: PortalPage) => void
  onPublish: (page: PortalPage) => void
  onUnpublish: (page: PortalPage) => void
  onDelete: (page: PortalPage) => Promise<void>
}

export function createPageColumns(
  handlers: PageColumnHandlers,
): TableColumn<PortalPage>[] {
  return [
    {
      accessorKey: 'title',
      header: 'Judul Halaman',
      meta: { strong: true, mobile: 'title' },
    },
    {
      accessorKey: 'slug',
      header: 'Alamat',
      meta: { mobileLabel: 'Alamat' },
      cell: ({ row }) => `/${row.original.slug}`,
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
          () => PAGE_STATUS_LABELS[row.original.status],
        ),
    },
    {
      accessorKey: 'publishedAt',
      header: 'Terbit',
      meta: { mobileLabel: 'Terbit' },
      cell: ({ row }) =>
        row.original.publishedAt ? formatDate(row.original.publishedAt) : '—',
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        const page = row.original
        const items = []
        if (handlers.canPublish) {
          if (page.status === 'PUBLISHED') {
            items.push({
              label: 'Tarik dari publikasi',
              icon: ArrowDownToLine,
              onClick: () => handlers.onUnpublish(page),
            })
          } else {
            items.push({
              label: 'Terbitkan',
              icon: Send,
              onClick: () => handlers.onPublish(page),
            })
          }
        }
        return h(ActionCell, {
          editLabel: 'Ubah',
          deleteLabel: 'Hapus',
          hideEdit: !handlers.canUpdate,
          hideDelete: !handlers.canDelete,
          deleteTitle: `Hapus halaman "${page.title}"?`,
          deleteDescription:
            'Menu navigasi yang mengarah ke halaman ini akan berhenti bekerja.',
          items,
          onEdit: () => handlers.onEdit(page),
          onDelete: async ({
            closeAlert,
            setLoading,
          }: {
            closeAlert: () => void
            setLoading: (state: boolean) => void
          }) => {
            setLoading(true)
            try {
              await handlers.onDelete(page)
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
