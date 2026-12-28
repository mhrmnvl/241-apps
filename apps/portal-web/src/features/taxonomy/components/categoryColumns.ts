import type { TableColumn } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActiveBadge, ActionCell, confirmedDelete } from '@mts241alikhlash/ui'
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
      cell: ({ row }) => h(ActiveBadge, { isActive: row.original.isActive }),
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
            ? confirmedDelete(() => handlers.onDelete(row.original))
            : undefined,
        }),
    })
  }

  return columns
}
