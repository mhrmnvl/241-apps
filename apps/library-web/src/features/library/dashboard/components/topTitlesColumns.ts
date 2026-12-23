import type { TableColumn } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { Button } from '@mts241alikhlash/ui/button'
import type { TopBorrowedTitle } from '../types'

export function createTopTitlesColumns(
  onView: (item: TopBorrowedTitle) => void,
): TableColumn<TopBorrowedTitle>[] {
  return [
    {
      accessorKey: 'title',
      header: 'Judul Buku',
      meta: { strong: true, mobile: 'title' },
    },
    {
      accessorKey: 'author',
      header: 'Pengarang',
      meta: { mobileLabel: 'Pengarang' },
    },
    {
      accessorKey: 'borrowCount',
      header: 'Total Dipinjam',
      meta: {
        align: 'right',
        mobileLabel: 'Total Dipinjam',
        mobileValue: (row) => `${row.borrowCount} kali`,
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          `${row.original.borrowCount} kali`,
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Button,
          {
            type: 'button',
            variant: 'outline',
            size: 'sm',
            onClick: () => onView(row.original),
          },
          () => 'Detail',
        ),
    },
  ]
}
