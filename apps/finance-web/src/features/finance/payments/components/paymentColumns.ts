import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import {
  PAYER_KIND_LABELS,
  PAYMENT_METHOD_LABELS,
  PAYMENT_STATUS_LABELS,
  PAYMENT_STATUS_VARIANTS,
} from '../../shared/config'
import { statusBadge, voidNote } from '../../shared/statusBadge'
import type {
  CashAccountItem,
  StudentPaymentItem,
  TableColumn,
} from '../../shared/types'
import type { PayerDirectoryEntry } from '../composables/usePayments'
import { createPaymentActionColumn } from './paymentActionColumn'

export interface PaymentColumnOptions {
  cashAccountsById: ReadonlyMap<string, CashAccountItem>
  payerDirectory: ReadonlyMap<string, PayerDirectoryEntry>
  canCreate: boolean
  canVoid: boolean
  onPrintReceipt: (row: StudentPaymentItem) => void
  onUploadProof: (row: StudentPaymentItem) => void
  onDownloadProof: (row: StudentPaymentItem) => void
  onVoid: (row: StudentPaymentItem) => void
}

export function createPaymentColumns(
  options: PaymentColumnOptions,
): TableColumn<StudentPaymentItem>[] {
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
      header: 'Tanggal',
      meta: {
        sortable: true,
        mobileLabel: 'Tanggal',
        mobileValue: (row: StudentPaymentItem) => formatDate(row.paymentDate),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
          formatDate(row.original.paymentDate),
        ),
    },
    {
      id: 'payerUserId',
      accessorKey: 'payerUserId',
      header: 'Pembayar',
      meta: {
        mobileLabel: 'Pembayar',
        mobileValue: (row: StudentPaymentItem) => {
          const entry = options.payerDirectory.get(row.payerUserId)
          return entry ? `${entry.name} (${entry.code})` : row.payerUserId
        },
      },
      cell: ({ row }) => {
        const entry = options.payerDirectory.get(row.original.payerUserId)
        if (!entry) {
          return h(
            'span',
            { class: 'tabular-nums text-muted-foreground' },
            row.original.payerUserId,
          )
        }
        return h('div', { class: 'flex flex-col' }, [
          h('span', entry.name),
          h(
            'span',
            { class: 'text-control text-muted-foreground tabular-nums' },
            `${entry.code} · ${PAYER_KIND_LABELS[entry.kind]}`,
          ),
        ])
      },
    },
    {
      id: 'cashAccountId',
      header: 'Akun Kas',
      meta: {
        mobileLabel: 'Akun Kas',
        mobileValue: (row: StudentPaymentItem) =>
          options.cashAccountsById.get(row.cashAccountId)?.name ?? '-',
      },
      cell: ({ row }) =>
        options.cashAccountsById.get(row.original.cashAccountId)?.name ?? '-',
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
      header: 'Total Bayar',
      meta: {
        align: 'right',
        sortable: true,
        mobileLabel: 'Total Bayar',
        mobileValue: (row: StudentPaymentItem) => formatRupiah(row.totalAmount),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium tabular-nums whitespace-nowrap' },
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
      cell: ({ row }) =>
        statusBadge(
          PAYMENT_STATUS_LABELS[row.original.status],
          PAYMENT_STATUS_VARIANTS[row.original.status],
          voidNote(row.original),
        ),
    },
    createPaymentActionColumn(options),
  ]
}
