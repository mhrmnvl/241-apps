import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
} from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import type { Subject, SubjectColumnActions } from '../types'

export function createSubjectColumns(
  actions: SubjectColumnActions,
): DataTableColumnDef<Subject>[] {
  const columns: DataTableColumnDef<Subject>[] = [
    {
      id: 'code',
      header: 'Kode',
      accessorKey: 'code',
      meta: { align: 'center' },
      cell: ({ row }) => row.original.code ?? '-',
    },
    {
      id: 'name',
      header: 'Nama Mata Pelajaran',
      accessorKey: 'name',
      meta: { align: 'left' },
      cell: ({ row }) => row.original.name,
    },
  ]

  if (actions.showActions !== false) {
    columns.push({
      id: 'actions',
      header: 'Opsi',
      cell: ({ row }) => {
        const subject = row.original
        return h(ActionCell, {
          hideEdit: actions.canUpdate === false,
          hideDelete: actions.canDelete === false,
          deleteTitle: 'Hapus Mata Pelajaran?',
          deleteDescription:
            'Data mata pelajaran ini akan dihapus secara permanen.',
          onEdit: () => actions.onEdit?.(subject),
          onDelete: (callbacks: DeleteActionCallbacks) =>
            actions.onDelete?.(subject, callbacks),
        })
      },
    })
  }

  return columns
}
