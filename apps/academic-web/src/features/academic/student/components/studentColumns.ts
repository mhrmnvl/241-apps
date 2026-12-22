import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import type { Grade } from '@/features/academic/grade'
import type { Student, StudentColumnActions, StudentSortBy } from '../types'

export const STUDENT_SORT_BY: Record<string, StudentSortBy> = {
  nis: 'nis',
  nisn: 'nisn',
  name: 'name',
  username: 'username',
  gender: 'gender',
  level: 'grade',
  class: 'classroom',
  status: 'status',
}

export function sortableOnServer(
  columns: DataTableColumnDef<Student>[],
): DataTableColumnDef<Student>[] {
  return columns.map((column) =>
    (column.id ?? '') in STUDENT_SORT_BY
      ? { ...column, meta: { ...column.meta, sortable: true } }
      : column,
  )
}

export function resolveStudentGradeName(
  student: Student,
  grades: Grade[],
): string {
  const fromDto = student.grade?.name
  if (fromDto) return gradeText(fromDto)
  const fromList = grades.find((g) => g.id === student.gradeId)?.name
  return gradeText(fromList)
}

export function createStudentColumns(
  actions: StudentColumnActions,
  grades: Grade[] = [],
): DataTableColumnDef<Student>[] {
  const columns: DataTableColumnDef<Student>[] = [
    {
      id: 'nis',
      header: 'NIS',
      accessorKey: 'nis',
      cell: ({ row }) => row.original.nis,
    },
    {
      id: 'nisn',
      header: 'NISN',
      accessorKey: 'nisn',
      cell: ({ row }) => row.original.nisn,
    },
    {
      id: 'name',
      header: 'Nama Lengkap',
      meta: { align: 'left' },
      accessorFn: (row) => row.user.profile?.name ?? '',
      cell: ({ row }) => row.original.user.profile?.name || '-',
    },
    {
      id: 'gender',
      header: 'L/P',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const g = row.original.user.profile?.gender?.toLowerCase()
        if (g === 'male') return 'L'
        if (g === 'female') return 'P'
        return row.original.user.profile?.gender || '-'
      },
    },
    {
      id: 'level',
      header: 'Tingkat',
      meta: { sortKind: 'grade', align: 'center' },
      cell: ({ row }) => resolveStudentGradeName(row.original, grades),
    },
    {
      id: 'class',
      header: 'Rombel',
      meta: { align: 'center' },
      cell: ({ row }) => row.original.enrollments[0]?.classroom.code ?? '-',
    },
    {
      id: 'status',
      header: 'Status',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const isActive = row.original.user.isActive
        return h(Badge, { variant: isActive ? 'default' : 'secondary' }, () =>
          isActive ? 'Aktif' : 'Nonaktif',
        )
      },
    },
  ]

  if (actions.canReadProfiles || actions.canUpdate || actions.canDelete) {
    columns.push({
      id: 'actions',
      header: 'Opsi',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const student = row.original
        return h(ActionCell, {
          viewLabel: actions.canReadProfiles ? 'Lihat Detail' : undefined,
          hideEdit: !actions.canUpdate,
          hideDelete: !actions.canDelete,
          deleteTitle: 'Hapus Siswa?',
          deleteDescription: `Yakin ingin menghapus data siswa "${student.user.profile?.name || ''}"? Tindakan ini tidak dapat dibatalkan.`,
          onView: () => actions.onViewDetail?.(student),
          onEdit: () => actions.onEdit?.(student),
          onDelete: (callbacks: {
            closeAlert: () => void
            setLoading: (v: boolean) => void
          }) => actions.onDelete?.(student, callbacks),
        })
      },
    })
  }

  return sortableOnServer(columns)
}
