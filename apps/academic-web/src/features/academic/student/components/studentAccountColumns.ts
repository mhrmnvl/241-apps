import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActiveBadge, ActionCell } from '@mts241alikhlash/ui'
import type { Grade } from '@/features/academic/grade'
import type { Student, StudentColumnActions } from '../types'
import { resolveStudentGradeName, sortableOnServer } from './studentColumns'

export function createStudentAccountColumns(
  actions: Pick<StudentColumnActions, 'canUpdate' | 'onToggleActive'>,
  grades: Grade[] = [],
): DataTableColumnDef<Student>[] {
  const columns: DataTableColumnDef<Student>[] = [
    {
      id: 'name',
      header: 'Nama Lengkap',
      accessorFn: (row) => row.user.profile?.name ?? '',
      cell: ({ row }) => row.original.user.profile?.name || '-',
    },
    {
      id: 'username',
      header: 'Username',
      accessorFn: (row) => row.user.username,
      cell: ({ row }) => row.original.user.username || '-',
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
        return h(ActiveBadge, { isActive })
      },
    },
  ]

  if (actions.canUpdate) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const student = row.original
        const isActive = student.user.isActive
        return h(ActionCell, {
          hideEdit: true,
          hideDelete: true,
          manageLabel: isActive ? 'Nonaktifkan' : 'Aktifkan',
          onManage: () => {
            void actions.onToggleActive?.(student, !isActive)
          },
        })
      },
    })
  }

  return sortableOnServer(columns)
}
