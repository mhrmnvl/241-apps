import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Lock, LockOpen } from '@lucide/vue'
import { ActionCell, createPersonColumn } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { FiscalPeriodItem, TableColumn } from '../../shared/types'

export interface PeriodMonthRow {
  year: number
  month: number
  monthLabel: string
  status: FiscalPeriodItem['status']
  closedAt: string | null
  closedByName: string | null
  reopenReason: string | null
}

function formatTimestamp(iso: string | null): string {
  return formatDate(iso)
}

export interface PeriodColumnOptions {
  canClose: boolean
  canReopen: boolean
  onClose: (row: PeriodMonthRow) => void
  onReopen: (row: PeriodMonthRow) => void
}

export function createPeriodColumns(
  options: PeriodColumnOptions,
): TableColumn<PeriodMonthRow>[] {
  return [
    {
      accessorKey: 'month',
      header: 'Bulan',
      meta: {
        strong: true,
        mobile: 'title',
        mobileValue: (row: PeriodMonthRow) => row.monthLabel,
      },
      cell: ({ row }) => row.original.monthLabel,
    },
    {
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: PeriodMonthRow) =>
          row.status === 'CLOSED' ? 'Ditutup' : 'Terbuka',
      },
      cell: ({ row }) =>
        h(
          Badge,
          {
            variant: row.original.status === 'CLOSED' ? 'secondary' : 'success',
          },
          () => (row.original.status === 'CLOSED' ? 'Ditutup' : 'Terbuka'),
        ),
    },
    {
      id: 'closedAt',
      header: 'Tanggal Tutup',
      meta: {
        align: 'center',
        mobileLabel: 'Tanggal Tutup',
        mobileValue: (row: PeriodMonthRow) => formatTimestamp(row.closedAt),
        sortValue: (row: PeriodMonthRow) => row.closedAt ?? '',
      },
      cell: ({ row }) => formatTimestamp(row.original.closedAt),
    },
    createPersonColumn<PeriodMonthRow>(
      'closedByName',
      'Ditutup Oleh',
      (row) => row.closedByName,
    ),
    {
      id: 'reopenReason',
      header: 'Catatan Buka Kembali',
      meta: {
        align: 'left',
        mobileLabel: 'Catatan',
        mobileValue: (row: PeriodMonthRow) => row.reopenReason ?? '-',
      },
      cell: ({ row }) => row.original.reopenReason ?? '-',
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        const isClosed = row.original.status === 'CLOSED'
        const items = isClosed
          ? options.canReopen
            ? [
                {
                  label: 'Buka Kembali',
                  icon: LockOpen,
                  onClick: () => options.onReopen(row.original),
                },
              ]
            : []
          : options.canClose
            ? [
                {
                  label: 'Tutup Periode',
                  icon: Lock,
                  onClick: () => options.onClose(row.original),
                },
              ]
            : []

        return h(ActionCell, {
          'data-period-month': row.original.month,
          hideEdit: true,
          hideDelete: true,
          items,
        })
      },
    },
  ]
}
