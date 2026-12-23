import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { h, type VNode } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  TRANSFER_CONFIRMATION_STATUS_LABELS,
  TRANSFER_CONFIRMATION_STATUS_VARIANTS,
} from './config'
import type { TableColumn, TransferConfirmationItem } from './types'

const SMALL_TEXT = 'text-xs text-muted-foreground tabular-nums'

function withDetail(main: string, detail: string | null | undefined): VNode {
  return h('div', [
    h('div', main),
    detail ? h('div', { class: SMALL_TEXT }, detail) : null,
  ])
}

const payerColumn: TableColumn<TransferConfirmationItem> = {
  id: 'payer',
  header: 'Santri / Pendaftar',
  meta: { strong: true },
  cell: ({ row }) =>
    withDetail(row.original.payerName || '-', row.original.payerCode),
}

export function createTransferConfirmationColumns(options: {
  withPayer: boolean
  actions: (item: TransferConfirmationItem) => VNode
}): TableColumn<TransferConfirmationItem>[] {
  return [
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
    ...(options.withPayer ? [payerColumn] : []),
    {
      id: 'targetAccount',
      header: 'Rekening Tujuan',
      cell: ({ row }) =>
        withDetail(
          row.original.targetBankName || row.original.targetCashAccountName,
          row.original.targetAccountNumber,
        ),
    },
    {
      id: 'items',
      header: 'Rincian Tagihan',
      cell: ({ row }) =>
        h('div', { class: 'text-xs' }, [
          ...row.original.items.map((line) =>
            h(
              'div',
              { key: line.id },
              `${line.billItemDescription} (${formatRupiah(line.amount)})`,
            ),
          ),
          row.original.note
            ? h(
                'p',
                { class: 'mt-1 text-muted-foreground' },
                `Catatan: ${row.original.note}`,
              )
            : null,
        ]),
    },
    {
      id: 'amount',
      accessorKey: 'amount',
      header: 'Nominal',
      meta: {
        align: 'right',
        mobileValue: (row: TransferConfirmationItem) =>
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
      id: 'status',
      accessorKey: 'status',
      header: 'Status',
      cell: ({ row }) => statusCell(row.original),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'right' },
      cell: ({ row }) => options.actions(row.original),
    },
  ]
}

function statusCell(item: TransferConfirmationItem): VNode {
  return h('div', [
    h(
      Badge,
      { variant: TRANSFER_CONFIRMATION_STATUS_VARIANTS[item.status] },
      () => TRANSFER_CONFIRMATION_STATUS_LABELS[item.status],
    ),
    item.status === 'APPROVED' && item.studentPaymentReceiptNumber
      ? h(
          'p',
          { class: `mt-1 ${SMALL_TEXT}` },
          `Kuitansi: ${item.studentPaymentReceiptNumber}`,
        )
      : null,
    item.status === 'REJECTED' && item.rejectionReason
      ? h(
          'p',
          { class: 'mt-1 text-xs text-destructive' },
          `Alasan: ${item.rejectionReason}`,
        )
      : null,
  ])
}
