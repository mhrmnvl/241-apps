import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
} from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import type { CurriculumSubject, CurriculumSubjectField } from '../types'
import CurriculumSubjectNumberCell from './CurriculumSubjectNumberCell.vue'

interface CurriculumSubjectColumnActions {
  canUpdate: () => boolean
  hasDeletePermission: boolean
  canDelete: () => boolean
  isSaving: () => boolean
  isChanged: (id: string) => boolean
  draft: (
    id: string,
  ) =>
    | Partial<
        Record<
          CurriculumSubjectField,
          { input: string; error?: string | undefined }
        >
      >
    | undefined
  onEdit: (
    item: CurriculumSubject,
    field: CurriculumSubjectField,
    input: string,
  ) => void
  onDelete: (
    item: CurriculumSubject,
    callbacks: DeleteActionCallbacks,
  ) => Promise<void>
}

export function createCurriculumSubjectColumns(
  actions: CurriculumSubjectColumnActions,
): DataTableColumnDef<CurriculumSubject>[] {
  function numberCell(
    item: CurriculumSubject,
    field: CurriculumSubjectField,
    label: string,
    min: number,
    max: number,
  ) {
    if (!actions.canUpdate()) return item[field]
    const value = actions.draft(item.id)?.[field]
    return h(CurriculumSubjectNumberCell, {
      label: `${label} ${item.subject.name}`,
      value: value?.input ?? item[field],
      error: value?.error,
      min,
      max,
      disabled: actions.isSaving(),
      onEdit: (input: string) => actions.onEdit(item, field, input),
    })
  }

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
      meta: { mobile: 'title' },
      accessorFn: (row) => row.subject.name,
      cell: ({ row }) =>
        actions.isChanged(row.original.id)
          ? h('span', [
              row.original.subject.name,
              h(
                'span',
                { class: 'ml-2 text-xs text-muted-foreground' },
                'Diubah',
              ),
            ])
          : row.original.subject.name,
    },
    {
      id: 'hoursPerWeek',
      header: 'Jam/Minggu',
      meta: { align: 'center' },
      cell: ({ row }) =>
        numberCell(row.original, 'hoursPerWeek', 'Jam/Minggu', 1, 10),
    },
    {
      id: 'passingScore',
      header: 'KKM',
      meta: { align: 'center' },
      cell: ({ row }) =>
        numberCell(row.original, 'passingScore', 'KKM', 0, 100),
    },
  ]

  if (actions.hasDeletePermission) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      cell: ({ row }) => {
        if (!actions.canDelete()) return null
        return h(ActionCell, {
          hideEdit: true,
          deleteTitle: 'Hapus Mata Pelajaran?',
          deleteDescription:
            'Mata pelajaran ini akan dihapus dari kurikulum secara permanen.',
          onDelete: (callbacks: DeleteActionCallbacks) =>
            actions.onDelete(row.original, callbacks),
        })
      },
    })
  }

  return columns
}
