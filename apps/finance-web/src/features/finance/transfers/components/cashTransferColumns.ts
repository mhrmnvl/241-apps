import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { XCircle } from '@lucide/vue'
import { ActionCell, createPersonColumn } from '@mts241alikhlash/ui'
import { TRANSFER_STATUS_LABELS } from '../../shared/config'
import { statusBadge, voidNote } from '../../shared/statusBadge'
import type {
  CashAccountItem,
  CashTransferItem,
  FundItem,
  TableColumn,
} from '../../shared/types'

export function createCashTransferColumns(options: {
  cashAccountsById: ReadonlyMap<string, CashAccountItem>
  fundsById: ReadonlyMap<string, FundItem>
  canVoid: boolean
  onVoid: (row: CashTransferItem) => void
}): TableColumn<CashTransferItem>[] {
  const columns: TableColumn<CashTransferItem>[] = [
    {
      id: 'documentNumber',
      accessorKey: 'documentNumber',
      header: 'No. Bukti',
      meta: { strong: true, mobile: 'title', sortable: true },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.documentNumber),
    },
    {
      id: 'transferDate',
      accessorKey: 'transferDate',
      header: 'Tanggal',
      meta: {
        sortable: true,
        mobileLabel: 'Tanggal',
        mobileValue: (row: CashTransferItem) => formatDate(row.transferDate),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
          formatDate(row.original.transferDate),
        ),
    },
    {
      id: 'fromCashAccountId',
      header: 'Dari Kas',
      meta: {
        mobileLabel: 'Dari Kas',
        mobileValue: (row: CashTransferItem) =>
          options.cashAccountsById.get(row.fromCashAccountId)?.name ?? '-',
      },
      cell: ({ row }) =>
        options.cashAccountsById.get(row.original.fromCashAccountId)?.name ??
        '-',
    },
    {
      id: 'toCashAccountId',
      header: 'Ke Kas',
      meta: {
        mobileLabel: 'Ke Kas',
        mobileValue: (row: CashTransferItem) =>
          options.cashAccountsById.get(row.toCashAccountId)?.name ?? '-',
      },
      cell: ({ row }) =>
        options.cashAccountsById.get(row.original.toCashAccountId)?.name ?? '-',
    },
    {
      id: 'fundId',
      header: 'Pos Dana',
      meta: {
        mobileLabel: 'Pos Dana',
        mobileValue: (row: CashTransferItem) =>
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
        mobileValue: (row: CashTransferItem) => row.description,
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
        mobileValue: (row: CashTransferItem) => formatRupiah(row.amount),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium tabular-nums whitespace-nowrap' },
          formatRupiah(row.original.amount),
        ),
    },
    createPersonColumn<CashTransferItem>(
      'createdByName',
      'Dibuat Oleh',
      (row) => row.createdByName,
    ),
    {
      id: 'status',
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: CashTransferItem) =>
          TRANSFER_STATUS_LABELS[row.status],
      },
      cell: ({ row }) =>
        statusBadge(
          TRANSFER_STATUS_LABELS[row.original.status],
          row.original.status === 'POSTED' ? 'success' : 'outline',
          voidNote(row.original),
        ),
    },
  ]

  if (options.canVoid) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        if (row.original.status !== 'POSTED') return null
        return h(ActionCell, {
          'data-transfer-id': row.original.id,
          hideEdit: true,
          hideDelete: true,
          items: [
            {
              label: 'Batalkan',
              icon: XCircle,
              destructive: true,
              onClick: () => options.onVoid(row.original),
            },
          ],
        })
      },
    })
  }

  return columns
}
