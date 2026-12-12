import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import type { DeleteActionCallbacks } from '@/shared/table'
import type { ReferenceRecord } from '../types'

export interface ReferenceColumnsOptions {
  codeLabel: string
  nameLabel: string
  singularLabel: string
  canUpdate: boolean
  canDelete: boolean
  onEdit: (item: ReferenceRecord) => void
  onDelete: (
    item: ReferenceRecord,
    callbacks: DeleteActionCallbacks,
  ) => Promise<void>
}

export function createReferenceColumns(
  options: ReferenceColumnsOptions,
): DataTableColumnDef<ReferenceRecord>[] {
  const columns: DataTableColumnDef<ReferenceRecord>[] = [
    {
      accessorKey: 'code',
      header: options.codeLabel,
      meta: { align: 'center' },
      cell: ({ row }) => row.original.code,
    },
    {
      accessorKey: 'name',
      header: options.nameLabel,
      meta: { align: 'left' },
      cell: ({ row }) => row.original.name,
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
          deleteTitle: `Hapus ${options.singularLabel}?`,
          deleteDescription: `Yakin ingin menghapus ${options.singularLabel.toLowerCase()} "${item.name}"? Tindakan ini tidak dapat dibatalkan.`,
          onEdit: () => options.onEdit(item),
          onDelete: (callbacks: DeleteActionCallbacks) =>
            options.onDelete(item, callbacks),
        })
      },
    })
  }

  return columns
}
