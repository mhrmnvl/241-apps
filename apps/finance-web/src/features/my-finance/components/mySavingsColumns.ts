import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '@mts241alikhlash/ui/tooltip'
import {
  SAVINGS_TX_STATUS_LABELS,
  SAVINGS_TX_STATUS_VARIANTS,
  SAVINGS_TX_TYPE_LABELS,
  SAVINGS_TX_TYPE_VARIANTS,
} from '@/features/finance/shared/config'
import {
  formatAccountingDate,
  formatRupiah,
} from '@/features/finance/shared/format'
import type {
  StudentSavingsTransactionItem,
  TableColumn,
} from '@/features/finance/shared/types'

function renderSavingsStatusBadge(row: StudentSavingsTransactionItem) {
  const badge = h(
    Badge,
    { variant: SAVINGS_TX_STATUS_VARIANTS[row.status] },
    () => SAVINGS_TX_STATUS_LABELS[row.status],
  )
  if (!row.voidReason) return badge
  return h(TooltipProvider, null, () =>
    h(Tooltip, null, {
      default: () => [
        h(TooltipTrigger, { asChild: true }, () => badge),
        h(TooltipContent, null, () => row.voidReason),
      ],
    }),
  )
}

export function createMySavingsColumns(): TableColumn<StudentSavingsTransactionItem>[] {
  return [
    {
      id: 'slipNumber',
      accessorKey: 'slipNumber',
      header: 'No. Slip',
      meta: { strong: true, mobile: 'title', sortable: true },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.slipNumber),
    },
    {
      id: 'transactionDate',
      accessorKey: 'transactionDate',
      header: 'Tanggal',
      meta: {
        sortable: true,
        mobileLabel: 'Tanggal',
        mobileValue: (row: StudentSavingsTransactionItem) =>
          formatAccountingDate(row.transactionDate),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
          formatAccountingDate(row.original.transactionDate),
        ),
    },
    {
      id: 'type',
      accessorKey: 'type',
      header: 'Jenis',
      meta: {
        align: 'center',
        mobileLabel: 'Jenis',
        mobileValue: (row: StudentSavingsTransactionItem) =>
          SAVINGS_TX_TYPE_LABELS[row.type],
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: SAVINGS_TX_TYPE_VARIANTS[row.original.type] },
          () => SAVINGS_TX_TYPE_LABELS[row.original.type],
        ),
    },
    {
      id: 'amount',
      accessorKey: 'amount',
      header: 'Nominal',
      meta: {
        align: 'right',
        sortable: true,
        mobileLabel: 'Nominal',
        mobileValue: (row: StudentSavingsTransactionItem) =>
          formatRupiah(row.amount),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium tabular-nums whitespace-nowrap' },
          formatRupiah(row.original.amount),
        ),
    },
    {
      id: 'balanceAfter',
      accessorKey: 'balanceAfter',
      header: 'Saldo Akhir',
      meta: {
        align: 'right',
        sortable: true,
        mobileLabel: 'Saldo Akhir',
        mobileValue: (row: StudentSavingsTransactionItem) =>
          formatRupiah(row.balanceAfter),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-semibold tabular-nums whitespace-nowrap' },
          formatRupiah(row.original.balanceAfter),
        ),
    },
    {
      id: 'status',
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: StudentSavingsTransactionItem) =>
          SAVINGS_TX_STATUS_LABELS[row.status],
      },
      cell: ({ row }) => renderSavingsStatusBadge(row.original),
    },
    {
      id: 'note',
      accessorKey: 'note',
      header: 'Keterangan',
      meta: {
        mobileLabel: 'Keterangan',
        mobileValue: (row: StudentSavingsTransactionItem) => row.note ?? '-',
      },
      cell: ({ row }) => row.original.note ?? '-',
    },
  ]
}
