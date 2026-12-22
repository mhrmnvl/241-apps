import type { TableColumn } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import type { BookTitle } from '../types'

export interface TitleColumnHandlers {
  canManage: boolean
  onView: (title: BookTitle) => void
  onEdit: (title: BookTitle) => void
  onDelete: (title: BookTitle) => Promise<void>
}

export function createTitleColumns(
  handlers: TitleColumnHandlers,
): TableColumn<BookTitle>[] {
  return [
    {
      accessorKey: 'title',
      header: 'Judul Buku',
      meta: { strong: true, sortable: true, mobile: 'title' },
    },
    {
      accessorKey: 'author',
      header: 'Pengarang',
      meta: { sortable: true, mobileLabel: 'Pengarang' },
    },
    {
      accessorKey: 'categoryName',
      header: 'Kategori',
      meta: { mobileLabel: 'Kategori' },
    },
    {
      accessorKey: 'publishYear',
      header: 'Tahun',
      meta: {
        align: 'center',
        sortable: true,
        mobileLabel: 'Tahun',
        mobileValue: (row) => row.publishYear ?? '-',
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          row.original.publishYear ? String(row.original.publishYear) : '-',
        ),
    },
    {
      id: 'availability',
      header: 'Ketersediaan',
      enableSorting: false,
      meta: {
        align: 'center',
        mobileLabel: 'Tersedia',
        mobileValue: (row) => `${row.availableCopies}/${row.totalCopies}`,
      },
      cell: ({ row }) =>
        h(
          Badge,
          {
            variant: row.original.availableCopies > 0 ? 'success' : 'secondary',
          },
          () => `${row.original.availableCopies}/${row.original.totalCopies}`,
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        handlers.canManage
          ? h(ActionCell, {
              manageLabel: 'Eksemplar',
              editLabel: 'Ubah',
              deleteLabel: 'Hapus',
              deleteTitle: `Hapus judul "${row.original.title}"?`,
              deleteDescription:
                'Judul buku yang masih memiliki eksemplar aktif tidak dapat dihapus.',
              onManage: () => handlers.onView(row.original),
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
            })
          : h(
              Button,
              {
                type: 'button',
                variant: 'outline',
                size: 'sm',
                onClick: () => handlers.onView(row.original),
              },
              () => 'Detail',
            ),
    },
  ]
}
