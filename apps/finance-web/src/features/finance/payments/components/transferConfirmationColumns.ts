import { h } from 'vue'
import { createPersonColumn } from '@mts241alikhlash/ui'
import { Check, Download, Printer, X } from '@lucide/vue'
import { rowActionButton } from '../../shared/rowActionButton'
import {
  transferDetailColumns,
  transferNumberColumns,
} from '../../shared/transferConfirmationColumns'
import type { TableColumn, TransferConfirmationItem } from '../../shared/types'

export function createTransferConfirmationColumns(options: {
  canCreate: boolean
  onDownloadProof: (item: TransferConfirmationItem) => void
  onApprove: (item: TransferConfirmationItem) => void
  onReject: (item: TransferConfirmationItem) => void
  onPrintReceipt: (paymentId: string) => void
}): TableColumn<TransferConfirmationItem>[] {
  return [
    ...transferNumberColumns,
    {
      id: 'payer',
      header: 'Santri / Pendaftar',
      cell: ({ row }) =>
        h('div', [
          h('div', { class: 'font-medium' }, row.original.payerName || '-'),
          row.original.payerCode &&
            h(
              'div',
              { class: 'text-xs text-muted-foreground tabular-nums' },
              row.original.payerCode,
            ),
        ]),
    },
    ...transferDetailColumns,
    createPersonColumn<TransferConfirmationItem>(
      'reviewedByName',
      'Diperiksa Oleh',
      (row) => row.reviewedByName,
    ),
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'right' },
      cell: ({ row }) => {
        const item = row.original
        const paymentId = item.studentPaymentId
        return h(
          'div',
          { class: 'flex flex-wrap items-center justify-end gap-1.5' },
          [
            rowActionButton({
              testId: `transfer-download-proof-${item.id}`,
              label: 'Bukti',
              icon: Download,
              onClick: () => options.onDownloadProof(item),
            }),
            options.canCreate &&
              item.status === 'PENDING' && [
                rowActionButton({
                  testId: `transfer-approve-button-${item.id}`,
                  label: 'Terima',
                  icon: Check,
                  variant: 'default',
                  onClick: () => options.onApprove(item),
                }),
                rowActionButton({
                  testId: `transfer-reject-button-${item.id}`,
                  label: 'Tolak',
                  icon: X,
                  variant: 'destructive',
                  onClick: () => options.onReject(item),
                }),
              ],
            item.status === 'APPROVED' &&
              paymentId &&
              rowActionButton({
                testId: `transfer-receipt-button-${item.id}`,
                label: 'Kuitansi',
                icon: Printer,
                onClick: () => options.onPrintReceipt(paymentId),
              }),
          ],
        )
      },
    },
  ]
}
