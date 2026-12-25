import { h } from 'vue'
import { Pencil, Trash2 } from '@lucide/vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { WorkPattern } from '../types'

interface WorkPatternColumnOptions {
  canUpdate: boolean
  canDelete: boolean
  onEdit: (pattern: WorkPattern) => void
  onDelete: (pattern: WorkPattern) => void
}

export function createWorkPatternColumns(
  options: WorkPatternColumnOptions,
): DataTableColumnDef<WorkPattern>[] {
  const columns: DataTableColumnDef<WorkPattern>[] = [
    {
      id: 'name',
      header: 'Nama Pola Kerja',
      meta: { align: 'left' },
      cell: ({ row }) => row.original.name,
    },
    {
      id: 'workingDays',
      header: 'Hari Kerja',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const count = row.original.days.filter((d) => d.isWorkingDay).length
        return `${count} hari / minggu`
      },
    },
    {
      id: 'graceMinutes',
      header: 'Toleransi',
      meta: { align: 'center' },
      cell: ({ row }) => `${row.original.graceMinutes} menit`,
    },
    {
      id: 'isDefault',
      header: 'Kategori',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isDefault ? 'default' : 'secondary' },
          () => (row.original.isDefault ? 'Default' : 'Khusus'),
        ),
    },
  ]

  if (options.canUpdate || options.canDelete) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const pattern = row.original
        const items = [
          ...(options.canUpdate
            ? [
                {
                  label: 'Ubah',
                  icon: Pencil,
                  onClick: () => options.onEdit(pattern),
                },
              ]
            : []),
          ...(options.canDelete && !pattern.isDefault
            ? [
                {
                  label: 'Hapus',
                  icon: Trash2,
                  destructive: true,
                  onClick: () => options.onDelete(pattern),
                },
              ]
            : []),
        ]
        return h(ActionCell, { hideEdit: true, hideDelete: true, items })
      },
    })
  }

  return columns
}
