import type {
  DataTableColumnDef,
  ExternalSelectColumnOptions,
} from '@mts241alikhlash/ui'
import { createExternalSelectColumn } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { InventoryAssetUnit } from '../../assets/types'
import type { InventoryMetadata } from '../../reference-data/types'

export interface LendableUnitColumnOptions {
  metadata: InventoryMetadata
  selection: ExternalSelectColumnOptions<InventoryAssetUnit>
}

export function createLendableUnitColumns(
  options: LendableUnitColumnOptions,
): DataTableColumnDef<InventoryAssetUnit>[] {
  const locationById = new Map(
    options.metadata.locations.map((item) => [item.id, item]),
  )
  const conditionById = new Map(
    options.metadata.conditions.map((item) => [item.id, item]),
  )

  return [
    createExternalSelectColumn(options.selection),
    {
      id: 'unitNumber',
      accessorKey: 'unitNumber',
      header: 'No. Unit',
      cell: ({ row }) => row.original.unitNumber,
    },
    {
      id: 'assetName',
      header: 'Nama Aset',
      accessorFn: (row) => row.asset?.name ?? '-',
      cell: ({ row }) => row.original.asset?.name ?? '-',
    },
    {
      id: 'categoryName',
      header: 'Kategori',
      accessorFn: (row) => row.asset?.category?.name ?? '-',
      cell: ({ row }) => row.original.asset?.category?.name ?? '-',
    },
    {
      id: 'location',
      header: 'Lokasi',
      cell: ({ row }) => {
        const loc = row.original.location
        if (!loc) return '-'
        const detail = locationById.get(row.original.locationId)
        return detail?.building ? `${loc.name} (${detail.building})` : loc.name
      },
    },
    {
      id: 'condition',
      header: 'Kondisi',
      cell: ({ row }) => {
        const cond = row.original.condition
        if (!cond) return '-'
        const detail = conditionById.get(row.original.conditionId)
        const variant = detail?.isUsable === false ? 'destructive' : 'outline'
        return h(Badge, { variant }, () => cond.name)
      },
    },
  ]
}
