import { h } from 'vue'
import { Printer } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '@mts241alikhlash/ui/tooltip'
import {
  PAYMENT_METHOD_LABELS,
  PAYMENT_STATUS_LABELS,
  PAYMENT_STATUS_VARIANTS,
} from '@/features/finance/shared/config'
import {
  formatAccountingDate,
  formatRupiah,
} from '@/features/finance/shared/format'
import type {
  StudentPaymentItem,
  TableColumn,
} from '@/features/finance/shared/types'

function renderPaymentStatusBadge(row: StudentPaymentItem) {
  const badge = h(
    Badge,
    { variant: PAYMENT_STATUS_VARIANTS[row.status] },
    () => PAYMENT_STATUS_LABELS[row.status],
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

export function createMyPaymentColumns(options: {
  onPrintReceipt: (row: StudentPaymentItem) => void
}): TableColumn<StudentPaymentItem>[] {
  return [
    {
      id: 'receiptNumber',
      accessorKey: 'receiptNumber',
      header: 'No. Kuitansi',
      meta: { strong: true, mobile: 'title', sortable: true },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.receiptNumber),
    },
    {
      id: 'paymentDate',
      accessorKey: 'paymentDate',
      header: 'Tanggal Bayar',
      meta: {
        sortable: true,
        mobileLabel: 'Tanggal Bayar',
        mobileValue: (row: StudentPaymentItem) =>
          formatAccountingDate(row.paymentDate),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
          formatAccountingDate(row.original.paymentDate),
        ),
    },
    {
      id: 'paymentMethod',
      accessorKey: 'paymentMethod',
      header: 'Metode',
      meta: {
        mobileLabel: 'Metode',
        mobileValue: (row: StudentPaymentItem) =>
          PAYMENT_METHOD_LABELS[row.paymentMethod],
      },
      cell: ({ row }) => PAYMENT_METHOD_LABELS[row.original.paymentMethod],
    },
    {
      id: 'totalAmount',
      accessorKey: 'totalAmount',
      header: 'Total Dibayar',
      meta: {
        align: 'right',
        sortable: true,
        mobileLabel: 'Total Dibayar',
        mobileValue: (row: StudentPaymentItem) => formatRupiah(row.totalAmount),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-semibold tabular-nums whitespace-nowrap' },
          formatRupiah(row.original.totalAmount),
        ),
    },
    {
      id: 'status',
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: StudentPaymentItem) =>
          PAYMENT_STATUS_LABELS[row.status],
      },
      cell: ({ row }) => renderPaymentStatusBadge(row.original),
    },
    {
      id: 'actions',
      header: 'Kuitansi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Button,
          {
            type: 'button',
            variant: 'ghost',
            size: 'sm',
            'data-testid': `my-payment-receipt-button-${row.original.id}`,
            onClick: () => options.onPrintReceipt(row.original),
          },
          () => [h(Printer, { 'aria-hidden': 'true' }), 'Cetak Kuitansi'],
        ),
    },
  ]
}
