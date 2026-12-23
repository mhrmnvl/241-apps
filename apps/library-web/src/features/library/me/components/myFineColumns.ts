import type { TableColumn } from '@mts241alikhlash/ui'
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  FINE_REASON_LABELS,
  FINE_STATUS_LABELS,
  FINE_STATUS_VARIANTS,
} from '@/shared/labels'
import type { MyLoanFine } from '../types'

export function createMyFineColumns(): TableColumn<MyLoanFine>[] {
  return [
    {
      accessorKey: 'createdAt',
      header: 'Tanggal',
      meta: {
        mobileLabel: 'Tanggal',
        mobileValue: (row) => formatDate(row.createdAt),
      },
      cell: ({ row }) => formatDate(row.original.createdAt),
    },
    {
      accessorKey: 'reason',
      header: 'Alasan',
      meta: {
        strong: true,
        mobile: 'title',
        mobileValue: (row) => FINE_REASON_LABELS[row.reason],
      },
      cell: ({ row }) => FINE_REASON_LABELS[row.original.reason],
    },
    {
      accessorKey: 'amountRupiah',
      header: 'Nominal',
      meta: {
        align: 'right',
        mobileLabel: 'Nominal',
        mobileValue: (row) => formatRupiah(row.amountRupiah),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          formatRupiah(row.original.amountRupiah),
        ),
    },
    {
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row) => FINE_STATUS_LABELS[row.status],
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: FINE_STATUS_VARIANTS[row.original.status] },
          () => FINE_STATUS_LABELS[row.original.status],
        ),
    },
  ]
}
