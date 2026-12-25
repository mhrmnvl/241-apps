import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
} from '@mts241alikhlash/ui'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import type {
  StudentGraduation,
  StudentGraduationColumnActions,
} from '../types'

export function createStudentGraduationColumns(
  actions: StudentGraduationColumnActions,
): DataTableColumnDef<StudentGraduation>[] {
  const columns: DataTableColumnDef<StudentGraduation>[] = [
    {
      id: 'nis',
      header: 'NIS',
      meta: { align: 'center' },
      cell: ({ row }) =>
        actions.resolveNis(
          row.original.studentId,
          row.original.student?.user?.username,
        ),
    },
    {
      id: 'nisn',
      header: 'NISN',
      meta: { align: 'center' },
      cell: ({ row }) => actions.resolveNisn(row.original.studentId),
    },
    {
      id: 'studentName',
      header: 'Nama Siswa',
      meta: { mobile: 'title' },
      cell: ({ row }) => row.original.student?.user?.profile?.name ?? '-',
    },
    {
      id: 'academicYear',
      header: 'Tahun Ajaran',
      cell: ({ row }) => row.original.academicYear?.name ?? '-',
    },
    {
      id: 'graduationDate',
      header: 'Tanggal Lulus',
      meta: { align: 'center' },
      cell: ({ row }) =>
        row.original.graduationDate
          ? formatDate(row.original.graduationDate)
          : '-',
    },
    {
      id: 'certificateNo',
      header: 'No. Ijazah',
      cell: ({ row }) => row.original.certificateNo ?? '-',
    },
  ]

  if (actions.canUpdate || actions.canDelete) {
    columns.push({
      id: 'actions',
      header: 'Opsi',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const item = row.original
        return h(ActionCell, {
          hideEdit: !actions.canUpdate,
          hideDelete: !actions.canDelete,
          deleteTitle: 'Hapus Data Kelulusan?',
          deleteDescription:
            'Data kelulusan ini akan dihapus secara permanen. Status siswa TIDAK akan dikembalikan otomatis.',
          onEdit: () => actions.onEdit(item),
          onDelete: (callbacks: DeleteActionCallbacks) =>
            actions.onDelete(item, callbacks),
        })
      },
    })
  }

  return columns
}
