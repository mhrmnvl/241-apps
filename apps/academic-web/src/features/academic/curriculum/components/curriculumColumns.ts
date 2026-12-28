import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
} from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActiveBadge, ActionCell } from '@mts241alikhlash/ui'
import { formatEntityName } from '@mts241alikhlash/web-shared/utils/utils'
import type { Curriculum, CurriculumColumnActions } from '../types'

export function createCurriculumColumns(
  actions: CurriculumColumnActions,
): DataTableColumnDef<Curriculum>[] {
  const columns: DataTableColumnDef<Curriculum>[] = [
    {
      id: 'name',
      header: 'Kurikulum',
      accessorKey: 'name',
      meta: { align: 'left' },
      cell: ({ row }) => formatEntityName(row.original.name),
    },
    {
      id: 'academicYear',
      header: 'Tahun Ajaran',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const ayName = row.original.academicYear.name
        return ayName ? formatEntityName(ayName) : '-'
      },
    },
    {
      id: 'isActive',
      header: 'Status',
      meta: { align: 'center' },
      cell: ({ row }) => h(ActiveBadge, { isActive: row.original.isActive }),
    },
  ]

  if (actions.showActions !== false) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      cell: ({ row }) => {
        const curriculum = row.original
        return h(ActionCell, {
          viewLabel: 'Mata Pelajaran',
          hideEdit: actions.canUpdate === false,
          hideDelete: actions.canDelete === false,
          deleteTitle: 'Hapus Kurikulum?',
          deleteDescription:
            'Data kurikulum ini akan dihapus secara permanen dan tidak dapat dikembalikan.',
          onView:
            actions.canView !== false && actions.onView
              ? () => actions.onView?.(curriculum)
              : undefined,
          onEdit: () => actions.onEdit?.(curriculum),
          onDelete: (callbacks: DeleteActionCallbacks) =>
            actions.onDelete?.(curriculum, callbacks),
        })
      },
    })
  }

  return columns
}
