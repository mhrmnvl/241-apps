import { h, type Component } from 'vue'
import { Download, Printer, UploadCloud, XCircle } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type { StudentPaymentItem, TableColumn } from '../../shared/types'

export function createPaymentActionColumn(options: {
  canCreate: boolean
  canVoid: boolean
  onPrintReceipt: (row: StudentPaymentItem) => void
  onUploadProof: (row: StudentPaymentItem) => void
  onDownloadProof: (row: StudentPaymentItem) => void
  onVoid: (row: StudentPaymentItem) => void
}): TableColumn<StudentPaymentItem> {
  return {
    id: 'actions',
    header: 'Aksi',
    enableSorting: false,
    meta: { align: 'center' },
    cell: ({ row }) => {
      const payment = row.original
      const items: {
        label: string
        icon?: Component
        destructive?: boolean
        onClick: () => void
      }[] = [
        {
          label: 'Cetak Kuitansi',
          icon: Printer,
          onClick: () => options.onPrintReceipt(payment),
        },
      ]

      if (payment.proofFileId) {
        items.push({
          label: 'Unduh Bukti',
          icon: Download,
          onClick: () => options.onDownloadProof(payment),
        })
      }

      if (options.canCreate && payment.status !== 'VOIDED') {
        items.push({
          label: payment.proofFileId ? 'Ganti Bukti' : 'Unggah Bukti',
          icon: UploadCloud,
          onClick: () => options.onUploadProof(payment),
        })
      }

      if (options.canVoid && payment.status === 'POSTED') {
        items.push({
          label: 'Batalkan',
          icon: XCircle,
          destructive: true,
          onClick: () => options.onVoid(payment),
        })
      }

      if (items.length === 1) {
        return h(
          Button,
          {
            type: 'button',
            variant: 'outline',
            size: 'sm',
            'data-testid': `payment-receipt-button-${payment.id}`,
            onClick: items[0].onClick,
          },
          () => items[0].label,
        )
      }

      return h(ActionCell, {
        'data-payment-id': payment.id,
        hideEdit: true,
        hideDelete: true,
        items,
      })
    },
  }
}
