import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
} from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import type {
  TeachingAssignment,
  TeachingAssignmentColumnActions,
} from '../types'

export function createTeachingAssignmentColumns(
  actions: TeachingAssignmentColumnActions,
): DataTableColumnDef<TeachingAssignment>[] {
  const columns: DataTableColumnDef<TeachingAssignment>[] = [
    {
      id: 'employee',
      header: 'Guru',
      accessorFn: (row) => row.employee?.user?.profile.name ?? '-',
      cell: ({ row }) => row.original.employee?.user?.profile.name ?? '-',
    },
    {
      id: 'subject',
      header: 'Mata Pelajaran',
      accessorFn: (row) => row.subject.name,
      cell: ({ row }) => row.original.subject.name,
    },
    {
      id: 'grade',
      header: 'Tingkat',
      meta: { sortKind: 'grade' },
      cell: ({ row }) => gradeText(row.original.classroom.grade.name),
    },
    {
      id: 'classroom',
      header: 'Kelas',
      meta: { sortKind: 'grade' },
      cell: ({ row }) =>
        row.original.classroom.name || row.original.classroom.code,
    },
    {
      id: 'semester',
      header: 'Semester',
      cell: ({ row }) =>
        actions.semesterLabels?.[row.original.semesterId] ??
        row.original.semester.academicYear.name,
    },
  ]

  if (actions.showActions !== false) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      cell: ({ row }) => {
        const item = row.original
        return h(ActionCell, {
          hideEdit: actions.canUpdate === false,
          hideDelete: actions.canDelete === false,
          deleteTitle: 'Hapus Penugasan?',
          deleteDescription:
            'Hanya penugasan tanpa jadwal sebelum semester dimulai yang bisa dihapus. Untuk mengganti guru, pilih Ubah.',
          onEdit: () => actions.onEdit?.(item),
          onDelete: (callbacks: DeleteActionCallbacks) =>
            actions.onDelete?.(item, callbacks),
        })
      },
    })
  }

  return columns
}
