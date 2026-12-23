import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
} from '@mts241alikhlash/ui'
import { h } from 'vue'
import { Pencil, Printer } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import type { InventoryStatus } from '../../reference-data/types'
import { isUnitLocked } from '../logic/unitHelpers'
import type { InventoryAssetUnit } from '../types'

export interface UnitColumnActions {
  statuses: readonly InventoryStatus[]
  isSaving: boolean
  canUpdate: boolean
  canDelete: boolean
  onPrint: (unit: InventoryAssetUnit) => void
  onEdit: (unit: InventoryAssetUnit) => void
  onDelete: (
    unit: InventoryAssetUnit,
    callbacks: DeleteActionCallbacks,
  ) => void | Promise<void>
}

export function createUnitColumns(
  actions: UnitColumnActions,
): DataTableColumnDef<InventoryAssetUnit>[] {
  return [
    {
      id: 'select',
      enableSorting: false,
      enableHiding: false,
      size: 40,
      header: ({ table }) =>
        h(Checkbox, {
          modelValue: table.getIsAllPageRowsSelected()
            ? true
            : table.getIsSomePageRowsSelected()
              ? 'indeterminate'
              : false,
          'aria-label': 'Pilih semua unit',
          'onUpdate:modelValue': (value: boolean | 'indeterminate') => {
            table.toggleAllPageRowsSelected(value === true)
          },
        }),
      cell: ({ row }) =>
        h(Checkbox, {
          modelValue: row.getIsSelected(),
          'aria-label': 'Pilih unit',
          'onUpdate:modelValue': (value: boolean | 'indeterminate') => {
            row.toggleSelected(value === true)
          },
        }),
    },
    {
      id: 'unitNumber',
      accessorKey: 'unitNumber',
      header: 'No. Unit',
      cell: ({ row }) => h('span', row.original.unitNumber),
    },
    {
      id: 'condition',
      header: 'Kondisi',
      accessorFn: (row) => row.condition?.name ?? '-',
      cell: ({ row }) => row.original.condition?.name ?? '-',
    },
    {
      id: 'status',
      header: 'Status',
      accessorFn: (row) => row.status?.name ?? '-',
      cell: ({ row }) => row.original.status?.name ?? '-',
    },
    {
      id: 'location',
      header: 'Lokasi',
      accessorFn: (row) => row.location?.name ?? '-',
      cell: ({ row }) => row.original.location?.name ?? '-',
    },
    {
      id: 'actions',
      header: 'Aksi',
      meta: { align: 'center' },
      enableSorting: false,
      enableHiding: false,
      cell: ({ row }) => {
        const unit = row.original
        const locked = isUnitLocked(unit, actions.statuses)
        return h(ActionCell, {
          hideEdit: true,
          hideDelete: actions.isSaving || !actions.canDelete || locked,
          deleteTitle: 'Hapus Unit?',
          deleteDescription: `Apakah Anda yakin ingin menghapus unit "${unit.unitNumber}"? Tindakan ini tidak dapat dibatalkan.`,
          onDelete: (callbacks: DeleteActionCallbacks) => {
            void actions.onDelete(unit, callbacks)
          },
          items: [
            {
              label: 'Cetak label',
              icon: Printer,
              onClick: () => actions.onPrint(unit),
            },
            {
              label: 'Ubah',
              icon: Pencil,
              disabled: actions.isSaving || !actions.canUpdate,
              onClick: () => actions.onEdit(unit),
            },
          ],
        })
      },
    },
  ]
}
