import { h } from 'vue'
import { Download, Send, XCircle } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import type { CashTransactionItem, TableColumn } from '../../shared/types'

export interface TransactionActionOptions {
  canEdit: boolean
  canSubmit: boolean
  canVoid: boolean
  onView: (row: CashTransactionItem) => void
  onEdit: (row: CashTransactionItem) => void
  onSubmit: (row: CashTransactionItem) => void
  onVoid: (row: CashTransactionItem) => void
  onDownloadProof: (row: CashTransactionItem) => void
}

export function createTransactionActionColumn(
  options: TransactionActionOptions,
): TableColumn<CashTransactionItem> {
  return {
    id: 'actions',
    header: 'Aksi',
    enableSorting: false,
    meta: { align: 'center' },
    cell: ({ row }) => {
      const tx = row.original
      const editable =
        options.canEdit && (tx.status === 'DRAFT' || tx.status === 'REJECTED')
      const submittable =
        options.canSubmit &&
        tx.direction === 'OUTFLOW' &&
        (tx.status === 'DRAFT' || tx.status === 'REJECTED')
      const voidable = options.canVoid && tx.status === 'APPROVED'

      const items: {
        label: string
        icon?: typeof Send
        destructive?: boolean
        onClick: () => void
      }[] = []

      if (submittable) {
        items.push({
          label: 'Ajukan Persetujuan',
          icon: Send,
          onClick: () => options.onSubmit(tx),
        })
      }
      if (tx.proofFileId) {
        items.push({
          label: 'Unduh Bukti',
          icon: Download,
          onClick: () => options.onDownloadProof(tx),
        })
      }
      if (voidable) {
        items.push({
          label: 'Batalkan',
          icon: XCircle,
          destructive: true,
          onClick: () => options.onVoid(tx),
        })
      }

      return h(ActionCell, {
        'data-tx-id': tx.id,
        viewLabel: 'Detail',
        editLabel: 'Ubah',
        hideEdit: !editable,
        hideDelete: true,
        items,
        onView: () => options.onView(tx),
        onEdit: () => options.onEdit(tx),
      })
    },
  }
}
