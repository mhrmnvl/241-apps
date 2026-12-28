import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { CheckCircle2, XCircle } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import type {
  CashTransactionItem,
  FundItem,
  TableColumn,
} from '../../shared/types'

export function createApprovalColumns(options: {
  fundsById: ReadonlyMap<string, FundItem>
  onView: (tx: CashTransactionItem) => void
  onApprove: (tx: CashTransactionItem) => void
  onReject: (tx: CashTransactionItem) => void
}): TableColumn<CashTransactionItem>[] {
  return [
    {
      id: 'documentNumber',
      accessorKey: 'documentNumber',
      header: 'No. Bukti',
      meta: { strong: true, mobile: 'title', sortable: true },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.documentNumber),
    },
    {
      id: 'transactionDate',
      accessorKey: 'transactionDate',
      header: 'Tanggal',
      meta: {
        sortable: true,
        mobileLabel: 'Tanggal',
        mobileValue: (row: CashTransactionItem) =>
          formatDate(row.transactionDate),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
          formatDate(row.original.transactionDate),
        ),
    },
    {
      id: 'fundId',
      header: 'Pos Dana',
      meta: {
        mobileLabel: 'Pos Dana',
        mobileValue: (row: CashTransactionItem) =>
          options.fundsById.get(row.fundId)?.name ?? '-',
      },
      cell: ({ row }) =>
        options.fundsById.get(row.original.fundId)?.name ?? '-',
    },
    {
      id: 'description',
      accessorKey: 'description',
      header: 'Uraian',
      meta: {
        truncate: true,
        mobileLabel: 'Uraian',
        mobileValue: (row: CashTransactionItem) => row.description,
      },
      cell: ({ row }) => row.original.description,
    },
    {
      id: 'amount',
      accessorKey: 'amount',
      header: 'Nominal',
      meta: {
        align: 'right',
        sortable: true,
        mobileLabel: 'Nominal',
        mobileValue: (row: CashTransactionItem) => formatRupiah(row.amount),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium tabular-nums whitespace-nowrap' },
          formatRupiah(row.original.amount),
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        const tx = row.original
        return h(ActionCell, {
          'data-approval-id': tx.id,
          viewLabel: 'Tinjau',
          hideEdit: true,
          hideDelete: true,
          items: [
            {
              label: 'Setujui',
              icon: CheckCircle2,
              question: {
                title: `Setujui ${tx.documentNumber}?`,
                description: `Pengeluaran ${formatRupiah(tx.amount)} untuk "${tx.description}" langsung dicatat di buku kas.`,
              },
              onClick: () => options.onApprove(tx),
            },
            {
              label: 'Tolak',
              icon: XCircle,
              destructive: true,
              onClick: () => options.onReject(tx),
            },
          ],
          onView: () => options.onView(tx),
        })
      },
    },
  ]
}
