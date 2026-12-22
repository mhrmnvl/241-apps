import type { TableColumn } from '@mts241alikhlash/ui'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { LOAN_STATUS_LABELS, LOAN_STATUS_VARIANTS } from '@/shared/labels'
import type { MyBookLoan } from '../types'

export function createMyLoanColumns(): TableColumn<MyBookLoan>[] {
  return [
    {
      accessorKey: 'copyCode',
      header: 'Kode',
      meta: { mobileLabel: 'Kode' },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.copyCode),
    },
    {
      accessorKey: 'title',
      header: 'Judul Buku',
      meta: { strong: true, mobile: 'title' },
    },
    {
      accessorKey: 'borrowedAt',
      header: 'Tgl Pinjam',
      meta: {
        mobileLabel: 'Tgl Pinjam',
        mobileValue: (row) => formatDate(row.borrowedAt),
      },
      cell: ({ row }) => formatDate(row.original.borrowedAt),
    },
    {
      accessorKey: 'dueDate',
      header: 'Jatuh Tempo',
      meta: {
        mobileLabel: 'Jatuh Tempo',
        mobileValue: (row) => formatDate(row.dueDate),
      },
      cell: ({ row }) => formatDate(row.original.dueDate),
    },
    {
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row) =>
          row.isOverdue ? 'Terlambat' : LOAN_STATUS_LABELS[row.status],
      },
      cell: ({ row }) =>
        h(
          Badge,
          {
            variant: row.original.isOverdue
              ? 'destructive'
              : LOAN_STATUS_VARIANTS[row.original.status],
          },
          () =>
            row.original.isOverdue
              ? 'Terlambat'
              : LOAN_STATUS_LABELS[row.original.status],
        ),
    },
  ]
}
