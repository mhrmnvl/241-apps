import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { DeleteActionCallbacks } from '@/shared/table'
import type { Position } from '../types'

export interface PositionColumnOptions {
  canUpdate: boolean
  canDelete: boolean
  onEdit: (item: Position) => void
  onDelete: (item: Position, callbacks: DeleteActionCallbacks) => Promise<void>
}

export function createPositionColumns(
  options: PositionColumnOptions,
): DataTableColumnDef<Position>[] {
  const columns: DataTableColumnDef<Position>[] = [
    {
      accessorKey: 'name',
      header: 'Nama Jabatan',
      meta: { align: 'left' },
      cell: ({ row }) => row.original.name,
    },
    {
      id: 'category',
      header: 'Kategori',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: 'outline' },
          () => row.original.category?.name ?? '-',
        ),
      accessorFn: (row) => row.category?.name,
    },
    {
      accessorKey: 'isActive',
      header: 'Status',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isActive ? 'default' : 'secondary' },
          () => (row.original.isActive ? 'Aktif' : 'Nonaktif'),
        ),
    },
  ]

  if (options.canUpdate || options.canDelete) {
    columns.push({
      id: 'actions',
      header: 'Opsi',
      cell: ({ row }) => {
        const item = row.original
        return h(ActionCell, {
          hideEdit: !options.canUpdate,
          hideDelete: !options.canDelete,
          deleteTitle: 'Hapus Jabatan?',
          deleteDescription: `Yakin ingin menghapus jabatan "${item.name}"? Tindakan ini tidak dapat dibatalkan.`,
          onEdit: () => options.onEdit(item),
          onDelete: (callbacks: DeleteActionCallbacks) =>
            options.onDelete(item, callbacks),
        })
      },
    })
  }

  return columns
}
