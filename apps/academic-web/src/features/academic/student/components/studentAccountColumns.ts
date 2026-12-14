import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { Grade } from '@/features/academic/grade'
import type { DataTableColumnDef } from '@/shared/table'
import type { Student, StudentColumnActions } from '../types'
import { resolveStudentGradeName, sortableOnServer } from './studentColumns'

export function createStudentAccountColumns(
  actions: StudentColumnActions,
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
      id: 'identifier',
      header: 'Username',
      accessorFn: (row) => row.user.identifier,
      cell: ({ row }) => row.original.user.identifier || '-',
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

  if (actions.canUpdate || actions.canDelete) {
    columns.push({
      id: 'actions',
      header: 'Opsi',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const student = row.original
        const isActive = student.user.isActive
        return h(ActionCell, {
          hideEdit: true,
          hideDelete: !actions.canDelete,
          manageLabel: actions.canUpdate
            ? isActive
              ? 'Nonaktifkan'
              : 'Aktifkan'
            : undefined,
          deleteTitle: 'Hapus Akun Siswa?',
          deleteDescription: `Yakin ingin menghapus akun "${student.user.identifier}" milik ${student.user.profile?.name || ''}? Tindakan ini tidak dapat dibatalkan.`,
          onManage: () => {
            void actions.onToggleActive?.(student, !isActive)
          },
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
