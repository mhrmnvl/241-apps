import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  TRANSFER_CONFIRMATION_STATUS_LABELS,
  TRANSFER_CONFIRMATION_STATUS_VARIANTS,
} from './config'
import type { TableColumn, TransferConfirmationItem } from './types'

type TransferColumn = TableColumn<TransferConfirmationItem>

const MUTED_LINE = 'text-xs text-muted-foreground'

export const transferNumberColumns: TransferColumn[] = [
  {
    id: 'confirmationNumber',
    accessorKey: 'confirmationNumber',
    header: 'No. Konfirmasi',
    meta: { strong: true, mobile: 'title' },
    cell: ({ row }) =>
      h('span', { class: 'tabular-nums' }, row.original.confirmationNumber),
  },
  {
    id: 'transferDate',
    accessorKey: 'transferDate',
    header: 'Tgl Transfer',
    meta: {
      mobileValue: (row: TransferConfirmationItem) =>
        formatDate(row.transferDate),
    },
    cell: ({ row }) =>
      h(
        'span',
        { class: 'tabular-nums whitespace-nowrap' },
        formatDate(row.original.transferDate),
      ),
  },
]

export const transferDetailColumns: TransferColumn[] = [
  {
    id: 'targetAccount',
    header: 'Rekening Tujuan',
    cell: ({ row }) =>
      h('div', [
        h(
          'div',
          row.original.targetBankName || row.original.targetCashAccountName,
        ),
        row.original.targetAccountNumber &&
          h(
            'div',
            { class: [MUTED_LINE, 'tabular-nums'] },
            row.original.targetAccountNumber,
          ),
      ]),
  },
  {
    id: 'items',
    header: 'Rincian Tagihan',
    cell: ({ row }) =>
      h('div', [
        ...row.original.items.map((line) =>
          h(
            'div',
            { class: 'text-xs' },
            `${line.billItemDescription} (${formatRupiah(line.amount)})`,
          ),
        ),
        row.original.note &&
          h(
            'p',
            { class: [MUTED_LINE, 'mt-1'] },
            `Catatan: ${row.original.note}`,
          ),
      ]),
  },
  {
    id: 'amount',
    accessorKey: 'amount',
    header: 'Nominal',
    meta: {
      align: 'right',
      mobileValue: (row: TransferConfirmationItem) => formatRupiah(row.amount),
    },
    cell: ({ row }) =>
      h(
        'span',
        { class: 'font-semibold tabular-nums whitespace-nowrap' },
        formatRupiah(row.original.amount),
      ),
  },
  {
    id: 'status',
    accessorKey: 'status',
    header: 'Status',
    cell: ({ row }) => {
      const { status, studentPaymentReceiptNumber, rejectionReason } =
        row.original
      return h('div', [
        h(
          Badge,
          { variant: TRANSFER_CONFIRMATION_STATUS_VARIANTS[status] },
          () => TRANSFER_CONFIRMATION_STATUS_LABELS[status],
        ),
        status === 'APPROVED' &&
          studentPaymentReceiptNumber &&
          h(
            'p',
            { class: [MUTED_LINE, 'mt-1 tabular-nums'] },
            `Kuitansi: ${studentPaymentReceiptNumber}`,
          ),
        status === 'REJECTED' &&
          rejectionReason &&
          h(
            'p',
            { class: 'mt-1 text-xs text-destructive' },
            `Alasan: ${rejectionReason}`,
          ),
      ])
    },
  },
]
