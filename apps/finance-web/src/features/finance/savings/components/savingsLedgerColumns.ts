import { h, type Component } from 'vue'
import { Printer, XCircle } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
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
} from '../../shared/config'
import { formatAccountingDate, formatRupiah } from '../../shared/format'
import type {
  CashAccountItem,
  StudentSavingsTransactionItem,
  TableColumn,
} from '../../shared/types'

function renderLedgerStatusBadge(row: StudentSavingsTransactionItem) {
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

export function createSavingsLedgerColumns(options: {
  cashAccountsById: ReadonlyMap<string, CashAccountItem>
  canVoid: boolean
  onPrintSlip: (row: StudentSavingsTransactionItem) => void
  onVoid: (row: StudentSavingsTransactionItem) => void
}): TableColumn<StudentSavingsTransactionItem>[] {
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
      id: 'cashAccountId',
      header: 'Akun Kas',
      meta: {
        mobileLabel: 'Akun Kas',
        mobileValue: (row: StudentSavingsTransactionItem) =>
          options.cashAccountsById.get(row.cashAccountId)?.name ?? '-',
      },
      cell: ({ row }) =>
        options.cashAccountsById.get(row.original.cashAccountId)?.name ?? '-',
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
        mobileLabel: 'Saldo Akhir',
        mobileValue: (row: StudentSavingsTransactionItem) =>
          formatRupiah(row.balanceAfter),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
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
      cell: ({ row }) => renderLedgerStatusBadge(row.original),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        const tx = row.original
        const items: {
          label: string
          icon?: Component
          destructive?: boolean
          onClick: () => void
        }[] = [
          {
            label: 'Cetak Slip',
            icon: Printer,
            onClick: () => options.onPrintSlip(tx),
          },
        ]

        if (options.canVoid && tx.status === 'POSTED') {
          items.push({
            label: 'Batalkan',
            icon: XCircle,
            destructive: true,
            onClick: () => options.onVoid(tx),
          })
        }

        if (items.length === 1) {
          return h(
            Button,
            {
              type: 'button',
              variant: 'ghost',
              size: 'sm',
              'data-testid': `savings-slip-button-${tx.id}`,
              onClick: items[0].onClick,
            },
            () => items[0].label,
          )
        }

        return h(ActionCell, {
          'data-savings-tx-id': tx.id,
          hideEdit: true,
          hideDelete: true,
          items,
        })
      },
    },
  ]
}
