import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { h, type VNode } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  CASHIER_DEPOSIT_STATUS_LABELS,
  CASHIER_DEPOSIT_STATUS_VARIANTS,
} from '../../shared/config'
import type { CashierDepositItem, TableColumn } from '../../shared/types'

export function createDepositColumns(
  actions: (deposit: CashierDepositItem) => VNode,
): TableColumn<CashierDepositItem>[] {
  return [
    {
      id: 'depositNumber',
      accessorKey: 'depositNumber',
      header: 'No. Setoran',
      meta: { strong: true, mobile: 'title' },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.depositNumber),
    },
    {
      id: 'depositDate',
      accessorKey: 'depositDate',
      header: 'Tanggal Setor',
      meta: {
        mobileValue: (row: CashierDepositItem) => formatDate(row.depositDate),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
          formatDate(row.original.depositDate),
        ),
    },
    {
      id: 'documents',
      header: 'Dokumen',
      meta: {
        align: 'right',
        mobileValue: (row: CashierDepositItem) => row.items.length,
      },
      cell: ({ row }) => row.original.items.length,
    },
    {
      id: 'totalAmount',
      accessorKey: 'totalAmount',
      header: 'Total Nominal',
      meta: {
        align: 'right',
        mobileValue: (row: CashierDepositItem) => formatRupiah(row.totalAmount),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium tabular-nums whitespace-nowrap' },
          formatRupiah(row.original.totalAmount),
        ),
    },
    {
      id: 'note',
      accessorKey: 'note',
      header: 'Catatan',
      meta: { mobileValue: (row: CashierDepositItem) => row.note },
      cell: ({ row }) => row.original.note || '-',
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
      cell: ({ row }) => actions(row.original),
    },
  ]
}

function statusCell(deposit: CashierDepositItem): VNode {
  return h('div', [
    h(
      Badge,
      { variant: CASHIER_DEPOSIT_STATUS_VARIANTS[deposit.status] },
      () => CASHIER_DEPOSIT_STATUS_LABELS[deposit.status],
    ),
    deposit.status === 'REJECTED' && deposit.rejectionReason
      ? h(
          'p',
          { class: 'mt-1 text-xs text-destructive' },
          deposit.rejectionReason,
        )
      : null,
  ])
}
