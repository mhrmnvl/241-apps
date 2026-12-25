import type { TableColumn } from '@mts241alikhlash/ui'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { AlertTriangle, CheckCircle2, RefreshCw } from '@lucide/vue'
import { ActionCell, createPersonColumn } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  BORROWER_TYPE_LABELS,
  LOAN_STATUS_LABELS,
  LOAN_STATUS_VARIANTS,
} from '@/shared/labels'
import type { BookLoan } from '../types'

export interface LoanColumnHandlers {
  canManage: boolean
  onReturn: (loan: BookLoan) => void
  onRenew: (loan: BookLoan) => void
  onMarkLost: (loan: BookLoan) => void
}

export function createLoanColumns(
  handlers: LoanColumnHandlers,
): TableColumn<BookLoan>[] {
  const columns: TableColumn<BookLoan>[] = [
    {
      accessorKey: 'copyCode',
      header: 'Eksemplar',
      meta: { mobileLabel: 'Eksemplar' },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.copyCode),
    },
    {
      accessorKey: 'title',
      header: 'Judul Buku',
      meta: { strong: true, mobile: 'title' },
    },
    {
      accessorKey: 'borrowerType',
      header: 'Peminjam',
      meta: {
        align: 'center',
        mobileLabel: 'Tipe',
        mobileValue: (row) => BORROWER_TYPE_LABELS[row.borrowerType],
      },
      cell: ({ row }) => BORROWER_TYPE_LABELS[row.original.borrowerType],
    },
    {
      accessorKey: 'borrowedAt',
      header: 'Tgl Pinjam',
      meta: {
        sortable: true,
        mobileLabel: 'Tgl Pinjam',
        mobileValue: (row) => formatDate(row.borrowedAt),
      },
      cell: ({ row }) => formatDate(row.original.borrowedAt),
    },
    {
      accessorKey: 'dueDate',
      header: 'Jatuh Tempo',
      meta: {
        sortable: true,
        mobileLabel: 'Jatuh Tempo',
        mobileValue: (row) => formatDate(row.dueDate),
      },
      cell: ({ row }) =>
        h(
          'span',
          {
            class: row.original.isOverdue
              ? 'text-destructive tabular-nums'
              : 'tabular-nums',
          },
          formatDate(row.original.dueDate),
        ),
    },
    createPersonColumn<BookLoan>(
      'issuedByName',
      'Dipinjamkan Oleh',
      (row) => row.issuedByName,
    ),
    createPersonColumn<BookLoan>(
      'returnedByName',
      'Diterima Oleh',
      (row) => row.returnedByName,
    ),
    {
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        sortable: true,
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

  if (handlers.canManage) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        if (row.original.status !== 'ACTIVE') return '-'
        return h(ActionCell, {
          hideEdit: true,
          hideDelete: true,
          items: [
            {
              label: 'Kembalikan',
              icon: CheckCircle2,
              onClick: () => handlers.onReturn(row.original),
            },
            {
              label: 'Perpanjang',
              icon: RefreshCw,
              onClick: () => handlers.onRenew(row.original),
            },
            {
              label: 'Tandai Hilang',
              icon: AlertTriangle,
              destructive: true,
              onClick: () => handlers.onMarkLost(row.original),
            },
          ],
        })
      },
    })
  }

  return columns
}
