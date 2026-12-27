import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { RotateCcw, X } from '@lucide/vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import type { InventoryStatus } from '../../reference-data/types'
import { resolveLoanStatusBadge } from '../schemas/circulationSchemas'
import type { InventoryLoan } from '../types'

export interface LoanColumnOptions {
  rowOffset: number
  statuses: readonly InventoryStatus[]
  canUpdate: boolean
  canCancel: (loan: InventoryLoan) => boolean
  onReturn: (loan: InventoryLoan) => void
  onCancel: (loan: InventoryLoan) => void
}

export function createLoanColumns(
  options: LoanColumnOptions,
): DataTableColumnDef<InventoryLoan>[] {
  return [
    {
      id: 'no',
      header: 'No',
      enableSorting: false,
      enableHiding: false,
      cell: ({ row }) => options.rowOffset + row.index + 1,
    },
    {
      id: 'loanNumber',
      accessorKey: 'loanNumber',
      header: 'No. Pinjam',
      cell: ({ row }) => row.original.loanNumber,
    },
    {
      id: 'purpose',
      accessorKey: 'purpose',
      header: 'Tujuan',
      cell: ({ row }) => row.original.purpose,
    },
    {
      id: 'assets',
      header: 'Unit',
      cell: ({ row }) =>
        row.original.items
          .map((item) => item.unit?.unitNumber ?? '-')
          .join(', ') || '-',
    },
    {
      id: 'expectedReturnDate',
      header: 'Batas Kembali',
      cell: ({ row }) => formatDate(row.original.expectedReturnDate),
    },
    {
      id: 'actualReturnDate',
      header: 'Tgl Kembali',
      cell: ({ row }) => formatDate(row.original.actualReturnDate),
    },
    {
      id: 'status',
      header: 'Status',
      cell: ({ row }) => {
        const badge = resolveLoanStatusBadge(row.original, options.statuses)
        if (badge.label === '-') return '-'
        return h(Badge, { variant: badge.variant }, () => badge.label)
      },
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      enableHiding: false,
      cell: ({ row }) => {
        const loan = row.original
        if (options.canCancel(loan)) {
          return h(
            Button,
            {
              size: 'sm',
              variant: 'outline',
              onClick: () => options.onCancel(loan),
            },
            () => [h(X, { class: 'mr-1 size-4' }), 'Batalkan'],
          )
        }
        const badge = resolveLoanStatusBadge(loan, options.statuses)
        if (!badge.isReturnable || !options.canUpdate) return '-'
        return h(
          Button,
          {
            size: 'sm',
            variant: 'outline',
            onClick: () => options.onReturn(loan),
          },
          () => [h(RotateCcw, { class: 'mr-1 size-4' }), 'Kembalikan'],
        )
      },
    },
  ]
}
