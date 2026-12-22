import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { createExternalSelectColumn } from '@/shared/table'
import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
  ExternalSelectColumnOptions,
} from '@/shared/table'
import type { InventoryStatus } from '../../reference-data/types'
import { countAvailableUnits } from '../logic/unitHelpers'
import type { InventoryAsset } from '../types'

export interface AssetColumnOptions {
  rowOffset: number
  statuses: readonly InventoryStatus[]
  showActions?: boolean
  canUpdate?: boolean
  canDelete?: boolean
  selection?: ExternalSelectColumnOptions<InventoryAsset>
  onEdit?: (asset: InventoryAsset) => void
  onDelete?: (
    asset: InventoryAsset,
    callbacks: DeleteActionCallbacks,
  ) => void | Promise<void>
}

export function createAssetColumns(
  options: AssetColumnOptions,
): DataTableColumnDef<InventoryAsset>[] {
  const columns: DataTableColumnDef<InventoryAsset>[] = []

  if (options.selection) {
    columns.push(createExternalSelectColumn(options.selection))
  }

  columns.push(
    {
      id: 'no',
      header: 'No',
      cell: ({ row }) => options.rowOffset + row.index + 1,
      enableSorting: false,
      enableHiding: false,
    },
    {
      id: 'assetNumber',
      accessorKey: 'assetNumber',
      header: 'No. Aset',
      cell: ({ row }) => row.original.assetNumber,
    },
    {
      id: 'name',
      accessorKey: 'name',
      header: 'Nama Aset',
      cell: ({ row }) => row.original.name,
    },
    {
      id: 'category',
      header: 'Kategori',
      accessorFn: (row) => row.category?.name ?? '-',
      cell: ({ row }) => row.original.category?.name ?? '-',
    },
    {
      id: 'unitCount',
      header: 'Jumlah Unit',
      meta: { align: 'center' },
      accessorFn: (row) => row.units.length,
      cell: ({ row }) => row.original.units.length,
    },
    {
      id: 'available',
      header: 'Tersedia',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const units = row.original.units
        const avail = countAvailableUnits(units, options.statuses)
        return h(
          Badge,
          { variant: avail > 0 ? 'default' : 'secondary' },
          () => `${avail}/${units.length}`,
        )
      },
    },
    {
      id: 'purchasePrice',
      accessorKey: 'purchasePrice',
      header: 'Harga / Unit',
      cell: ({ row }) => formatRupiah(row.original.purchasePrice),
    },
  )

  if (options.showActions) {
    columns.push({
      id: 'actions',
      header: 'Opsi',
      enableSorting: false,
      enableHiding: false,
      cell: ({ row }) => {
        const asset = row.original
        return h(ActionCell, {
          hideEdit: !options.canUpdate,
          hideDelete: !options.canDelete,
          deleteTitle: 'Hapus Aset?',
          deleteDescription: `Apakah Anda yakin ingin menghapus data aset "${asset.name}" (${asset.assetNumber})? Tindakan ini tidak dapat dibatalkan.`,
          onEdit: () => {
            options.onEdit?.(asset)
          },
          onDelete: (callbacks: DeleteActionCallbacks) => {
            void options.onDelete?.(asset, callbacks)
          },
        })
      },
    })
  }

  return columns
}
