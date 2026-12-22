import type { TableColumn } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActionCell, confirmedDelete } from '@mts241alikhlash/ui'
import type { PostTag } from '../types'

export interface TagColumnHandlers {
  canUpdate: boolean
  canDelete: boolean
  onEdit: (tag: PostTag) => void
  onDelete: (tag: PostTag) => Promise<void>
}

export function createTagColumns(
  handlers: TagColumnHandlers,
): TableColumn<PostTag>[] {
  const columns: TableColumn<PostTag>[] = [
    {
      accessorKey: 'name',
      header: 'Nama Tag',
      meta: { strong: true, mobile: 'title' },
    },
    {
      accessorKey: 'slug',
      header: 'Slug',
      meta: { mobileLabel: 'Slug' },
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
          deleteTitle: `Hapus tag ${row.original.name}?`,
          deleteDescription:
            'Tag ini akan dilepas dari semua konten yang memakainya.',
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
