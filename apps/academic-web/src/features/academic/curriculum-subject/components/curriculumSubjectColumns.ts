import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
} from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import type {
  CurriculumSubject,
  CurriculumSubjectColumnActions,
} from '../types'

export function createCurriculumSubjectColumns(
  actions: CurriculumSubjectColumnActions,
): DataTableColumnDef<CurriculumSubject>[] {
  const columns: DataTableColumnDef<CurriculumSubject>[] = [
    {
      id: 'code',
      header: 'Kode',
      meta: { align: 'center' },
      cell: ({ row }) => row.original.subject.code ?? '-',
    },
    {
      id: 'subject',
      header: 'Mata Pelajaran',
      accessorFn: (row) => row.subject.name,
      cell: ({ row }) => row.original.subject.name,
    },
    {
      id: 'hoursPerWeek',
      header: 'Jam/Minggu',
      meta: { align: 'center' },
      cell: ({ row }) => row.original.hoursPerWeek,
    },
    {
      id: 'passingScore',
      header: 'KKM',
      meta: { align: 'center' },
      cell: ({ row }) => row.original.passingScore,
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
          deleteTitle: 'Hapus Mata Pelajaran?',
          deleteDescription:
            'Mata pelajaran ini akan dihapus dari kurikulum secara permanen.',
          onEdit: () => actions.onEdit?.(item),
          onDelete: (callbacks: DeleteActionCallbacks) =>
            actions.onDelete?.(item, callbacks),
        })
      },
    })
  }

  return columns
}
