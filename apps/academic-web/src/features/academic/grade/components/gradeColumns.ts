import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
} from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { Grade, GradeColumnActions } from '../types'

export function createGradeColumns(
  actions: GradeColumnActions,
): DataTableColumnDef<Grade>[] {
  const columns: DataTableColumnDef<Grade>[] = [
    {
      id: 'level',
      header: 'Tingkat',
      accessorKey: 'level',
      meta: { sortKind: 'grade', align: 'center' },
      cell: ({ row }) => row.original.level,
    },
    {
      id: 'name',
      header: 'Nama',
      accessorKey: 'name',
      meta: { align: 'center' },
      cell: ({ row }) => row.original.name,
    },
    {
      id: 'status',
      header: 'Status',
      meta: { align: 'center' },
      accessorFn: (row) => (row.isActive ? 'active' : 'inactive'),
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isActive ? 'default' : 'secondary' },
          () => (row.original.isActive ? 'Aktif' : 'Nonaktif'),
        ),
    },
  ]

  if (actions.showActions !== false) {
    columns.push({
      id: 'actions',
      header: 'Opsi',
      cell: ({ row }) => {
        const item = row.original
        return h(ActionCell, {
          hideEdit: actions.canUpdate === false,
          hideDelete: actions.canDelete === false,
          deleteTitle: 'Hapus Tingkat Kelas?',
          deleteDescription: `Yakin ingin menghapus tingkat "${item.name}"? Tindakan ini tidak dapat dibatalkan.`,
          onEdit: () => actions.onEdit?.(item),
          onDelete: (callbacks: DeleteActionCallbacks) =>
            actions.onDelete?.(item, callbacks),
        })
      },
    })
  }

  return columns
}
