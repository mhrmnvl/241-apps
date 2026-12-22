import type { TableColumn } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { PostCategory } from '../types'

export interface CategoryColumnHandlers {
  canUpdate: boolean
  canDelete: boolean
  onEdit: (category: PostCategory) => void
  onDelete: (category: PostCategory) => Promise<void>
}

export function createCategoryColumns(
  handlers: CategoryColumnHandlers,
): TableColumn<PostCategory>[] {
  const columns: TableColumn<PostCategory>[] = [
    {
      accessorKey: 'name',
      header: 'Nama Kategori',
      meta: { strong: true, mobile: 'title' },
    },
    {
      accessorKey: 'slug',
      header: 'Slug',
      meta: { mobileLabel: 'Slug' },
    },
    {
      accessorKey: 'displayOrder',
      header: 'Urutan',
      meta: { mobileLabel: 'Urutan' },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, String(row.original.displayOrder)),
    },
    {
      accessorKey: 'isActive',
      header: 'Status',
      meta: { mobileLabel: 'Status' },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isActive ? 'default' : 'secondary' },
          () => (row.original.isActive ? 'Aktif' : 'Nonaktif'),
        ),
    },
  ]

  if (handlers.canUpdate || handlers.canDelete) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          editLabel: 'Ubah',
          deleteLabel: 'Hapus',
          hideEdit: !handlers.canUpdate,
          hideDelete: !handlers.canDelete,
          deleteTitle: `Hapus kategori ${row.original.name}?`,
          deleteDescription:
            'Kategori yang masih dipakai konten aktif tidak dapat dihapus.',
          onEdit: handlers.canUpdate
            ? () => handlers.onEdit(row.original)
            : undefined,
          onDelete: handlers.canDelete
            ? async ({
                closeAlert,
                setLoading,
              }: {
                closeAlert: () => void
                setLoading: (state: boolean) => void
              }) => {
                setLoading(true)
                try {
                  await handlers.onDelete(row.original)
                  setLoading(false)
                  closeAlert()
                } catch {
                  setLoading(false)
                }
              }
            : undefined,
        }),
    })
  }

  return columns
}
