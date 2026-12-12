import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { formatInventoryDate } from '@/shared/format'
import type { PendingApproval } from '../types'

export interface ApprovalColumnOptions {
  canProcess: boolean
  onInspect: (approval: PendingApproval) => void
}

export function createApprovalColumns(
  options: ApprovalColumnOptions,
): DataTableColumnDef<PendingApproval>[] {
  const columns: DataTableColumnDef<PendingApproval>[] = [
    {
      id: 'no',
      header: 'No',
      enableSorting: false,
      enableHiding: false,
      cell: ({ row }) => row.index + 1,
    },
    {
      id: 'loanNumber',
      header: 'No. Pinjam',
      cell: ({ row }) => row.original.details?.loanNumber ?? '-',
    },
    {
      id: 'purpose',
      header: 'Tujuan',
      cell: ({ row }) => row.original.details?.purpose ?? '-',
    },
    {
      id: 'assets',
      header: 'Aset',
      cell: ({ row }) => {
        const items = row.original.details?.items ?? []
        return (
          items
            .map((item) => item.unit?.asset?.name ?? item.unit?.unitNumber)
            .filter((name): name is string => Boolean(name))
            .join(', ') || '-'
        )
      },
    },
    {
      id: 'expectedReturnDate',
      header: 'Batas Kembali',
      cell: ({ row }) =>
        formatInventoryDate(row.original.details?.expectedReturnDate),
    },
    {
      id: 'step',
      header: 'Tahapan Saat Ini',
      cell: ({ row }) => {
        const seq = row.original.currentStepSequence
        const step = row.original.workflow?.steps.find(
          (item) => item.stepSequence === seq,
        )
        return step ? `Step ${seq}: ${step.approverRoleCode}` : `Step ${seq}`
      },
    },
  ]

  if (options.canProcess) {
    columns.push({
      id: 'actions',
      header: 'Tindakan',
      enableSorting: false,
      enableHiding: false,
      cell: ({ row }) =>
        h(
          Button,
          {
            size: 'sm',
            onClick: () => options.onInspect(row.original),
          },
          () => 'Periksa',
        ),
    })
  }

  return columns
}
