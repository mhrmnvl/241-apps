import type { TableColumn } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import type { BookCategory } from '../types'

export interface CategoryColumnHandlers {
  onEdit: (category: BookCategory) => void
  onDelete: (category: BookCategory) => Promise<void>
}

export function createCategoryColumns(
  handlers: CategoryColumnHandlers,
): TableColumn<BookCategory>[] {
  return [
    {
      accessorKey: 'code',
      header: 'Kode',
      meta: { mobileLabel: 'Kode' },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.code),
    },
    {
      accessorKey: 'name',
      header: 'Nama Kategori',
      meta: { strong: true, mobile: 'title' },
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          editLabel: 'Ubah',
          deleteLabel: 'Hapus',
          deleteTitle: `Hapus kategori ${row.original.name}?`,
          deleteDescription:
            'Kategori yang masih dipakai judul buku aktif tidak dapat dihapus.',
          onEdit: () => handlers.onEdit(row.original),
          onDelete: async ({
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
          },
        }),
    },
  ]
}
