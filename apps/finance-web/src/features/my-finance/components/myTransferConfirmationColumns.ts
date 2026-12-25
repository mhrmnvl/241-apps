import { Download } from '@lucide/vue'
import { rowActionButton } from '@/features/finance/shared/rowActionButton'
import {
  transferDetailColumns,
  transferNumberColumns,
} from '@/features/finance/shared/transferConfirmationColumns'
import type {
  TableColumn,
  TransferConfirmationItem,
} from '@/features/finance/shared/types'

export function createMyTransferConfirmationColumns(options: {
  onDownloadProof: (item: TransferConfirmationItem) => void
}): TableColumn<TransferConfirmationItem>[] {
  return [
    ...transferNumberColumns,
    ...transferDetailColumns,
    {
      id: 'actions',
      header: 'Bukti',
      enableSorting: false,
      meta: { align: 'right' },
      cell: ({ row }) =>
        rowActionButton({
          testId: `my-transfer-proof-button-${row.original.id}`,
          label: 'Unduh Bukti',
          icon: Download,
          onClick: () => options.onDownloadProof(row.original),
        }),
    },
  ]
}
