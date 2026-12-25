import { formatDateTime } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { InventoryMetadata } from '../../reference-data/types'
import type { InventoryHistory } from '../types'

export interface HistoryColumnOptions {
  rowOffset: number
  metadata: InventoryMetadata
}

export function createHistoryColumns(
  options: HistoryColumnOptions,
): DataTableColumnDef<InventoryHistory>[] {
  const statusById = new Map(
    options.metadata.statuses.map((item) => [item.id, item.name]),
  )
  const conditionById = new Map(
    options.metadata.conditions.map((item) => [item.id, item.name]),
  )

  return [
    {
      id: 'no',
      header: 'No',
      enableSorting: false,
      enableHiding: false,
      cell: ({ row }) => options.rowOffset + row.index + 1,
    },
    {
      id: 'unit',
      header: 'Unit Aset',
      cell: ({ row }) => {
        const unit = row.original.unit
        if (!unit) return '-'
        const name = unit.asset?.name ?? 'Aset'
        return `${name} (${unit.unitNumber})`
      },
    },
    {
      id: 'transactionType',
      header: 'Jenis Transaksi',
      cell: ({ row }) => {
        const tx = row.original.transactionType
        const variant = tx.direction === 'OUT' ? 'destructive' : 'default'
        return h(Badge, { variant }, () => tx.name)
      },
    },
    {
      id: 'previousStatus',
      header: 'Status Sebelumnya',
      cell: ({ row }) =>
        (row.original.previousStatusId
          ? statusById.get(row.original.previousStatusId)
          : undefined) ?? '-',
    },
    {
      id: 'newStatus',
      header: 'Status Baru',
      cell: ({ row }) =>
        (row.original.newStatusId
          ? statusById.get(row.original.newStatusId)
          : undefined) ?? '-',
    },
    {
      id: 'condition',
      header: 'Kondisi',
      cell: ({ row }) => {
        const prev = row.original.previousConditionId
          ? conditionById.get(row.original.previousConditionId)
          : undefined
        const next = row.original.newConditionId
          ? conditionById.get(row.original.newConditionId)
          : undefined
        if (!next) return '-'
        if (prev && prev !== next) return `${prev} → ${next}`
        return next
      },
    },
    {
      id: 'note',
      header: 'Catatan',
      cell: ({ row }) => row.original.note ?? '-',
    },
    {
      id: 'changedByName',
      header: 'Petugas',
      cell: ({ row }) => row.original.changedByName ?? '-',
    },
    {
      id: 'changedAt',
      header: 'Tanggal Log',
      cell: ({ row }) => formatDateTime(row.original.changedAt, { zone: true }),
    },
  ]
}
