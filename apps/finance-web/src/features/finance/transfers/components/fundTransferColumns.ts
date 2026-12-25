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
  FundItem,
  FundTransferItem,
  TableColumn,
} from '../../shared/types'

export function createFundTransferColumns(options: {
  cashAccountsById: ReadonlyMap<string, CashAccountItem>
  fundsById: ReadonlyMap<string, FundItem>
  canVoid: boolean
  onVoid: (row: FundTransferItem) => void
}): TableColumn<FundTransferItem>[] {
  const columns: TableColumn<FundTransferItem>[] = [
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
        mobileValue: (row: FundTransferItem) => formatDate(row.transferDate),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
          formatDate(row.original.transferDate),
        ),
    },
    {
      id: 'cashAccountId',
      header: 'Akun Kas',
      meta: {
        mobileLabel: 'Akun Kas',
        mobileValue: (row: FundTransferItem) =>
          options.cashAccountsById.get(row.cashAccountId)?.name ?? '-',
      },
      cell: ({ row }) =>
        options.cashAccountsById.get(row.original.cashAccountId)?.name ?? '-',
    },
    {
      id: 'fromFundId',
      header: 'Dari Pos',
      meta: {
        mobileLabel: 'Dari Pos',
        mobileValue: (row: FundTransferItem) =>
          options.fundsById.get(row.fromFundId)?.name ?? '-',
      },
      cell: ({ row }) =>
        options.fundsById.get(row.original.fromFundId)?.name ?? '-',
    },
    {
      id: 'toFundId',
      header: 'Ke Pos',
      meta: {
        mobileLabel: 'Ke Pos',
        mobileValue: (row: FundTransferItem) =>
          options.fundsById.get(row.toFundId)?.name ?? '-',
      },
      cell: ({ row }) =>
        options.fundsById.get(row.original.toFundId)?.name ?? '-',
    },
    {
      id: 'description',
      accessorKey: 'description',
      header: 'Uraian',
      meta: {
        truncate: true,
        mobileLabel: 'Uraian',
        mobileValue: (row: FundTransferItem) => row.description,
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
        mobileValue: (row: FundTransferItem) => formatRupiah(row.amount),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium tabular-nums whitespace-nowrap' },
          formatRupiah(row.original.amount),
        ),
    },
    createPersonColumn<FundTransferItem>(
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
        mobileValue: (row: FundTransferItem) =>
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
