import type { TableColumn } from '@mts241alikhlash/ui'
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Banknote, ShieldOff } from '@lucide/vue'
import { ActionCell, createPersonColumn } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  FINE_REASON_LABELS,
  FINE_STATUS_LABELS,
  FINE_STATUS_VARIANTS,
} from '@/shared/labels'
import type { LoanFine } from '../types'

export interface FineColumnHandlers {
  canManage: boolean
  onPay: (fine: LoanFine) => void
  onWaive: (fine: LoanFine) => void
}

export function createFineColumns(
  handlers: FineColumnHandlers,
): TableColumn<LoanFine>[] {
  const columns: TableColumn<LoanFine>[] = [
    {
      accessorKey: 'createdAt',
      header: 'Tanggal',
      meta: {
        mobileLabel: 'Tanggal',
        mobileValue: (row) => formatDate(row.createdAt),
      },
      cell: ({ row }) => formatDate(row.original.createdAt),
    },
    {
      accessorKey: 'reason',
      header: 'Alasan Denda',
      meta: {
        strong: true,
        mobile: 'title',
        mobileValue: (row) => FINE_REASON_LABELS[row.reason],
      },
      cell: ({ row }) => FINE_REASON_LABELS[row.original.reason],
    },
    {
      accessorKey: 'overdueDays',
      header: 'Terlambat',
      meta: {
        align: 'right',
        mobileLabel: 'Terlambat',
        mobileValue: (row) =>
          row.overdueDays > 0 ? `${row.overdueDays} hari` : '-',
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          row.original.overdueDays > 0
            ? `${row.original.overdueDays} hari`
            : '-',
        ),
    },
    {
      accessorKey: 'amountRupiah',
      header: 'Nominal',
      meta: {
        align: 'right',
        mobileLabel: 'Nominal',
        mobileValue: (row) => formatRupiah(row.amountRupiah),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          formatRupiah(row.original.amountRupiah),
        ),
    },
    {
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row) => FINE_STATUS_LABELS[row.status],
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: FINE_STATUS_VARIANTS[row.original.status] },
          () => FINE_STATUS_LABELS[row.original.status],
        ),
    },
    {
      accessorKey: 'waiveReason',
      header: 'Keterangan',
      meta: {
        mobileLabel: 'Keterangan',
        mobileValue: (row) => row.waiveReason ?? '-',
      },
      cell: ({ row }) => row.original.waiveReason ?? '-',
    },
    createPersonColumn<LoanFine>(
      'handledByName',
      'Petugas',
      (row) => row.handledByName,
    ),
  ]

  if (handlers.canManage) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        if (row.original.status !== 'UNPAID') return '-'
        return h(ActionCell, {
          hideEdit: true,
          hideDelete: true,
          items: [
            {
              label: 'Tandai Lunas',
              icon: Banknote,
              question: {
                title: 'Tandai Denda Lunas?',
                description: `Denda ${formatRupiah(row.original.amountRupiah)} dicatat sudah dibayar dan tidak bisa dikembalikan ke belum lunas.`,
              },
              onClick: () => handlers.onPay(row.original),
            },
            {
              label: 'Bebaskan Denda',
              icon: ShieldOff,
              onClick: () => handlers.onWaive(row.original),
            },
          ],
        })
      },
    })
  }

  return columns
}
