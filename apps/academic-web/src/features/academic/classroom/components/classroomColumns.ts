import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
} from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { formatEntityName } from '@mts241alikhlash/web-shared/utils/utils'
import { resolveClassroomSupervisorName } from '../logic/availableStudents'
import type { Classroom, ClassroomColumnActions } from '../types'

export function createClassroomColumns(
  actions: ClassroomColumnActions,
): DataTableColumnDef<Classroom>[] {
  const columns: DataTableColumnDef<Classroom>[] = [
    {
      id: 'displayName',
      header: 'Nama Kelas',
      accessorKey: 'displayName',
      meta: { align: 'center' },
      cell: ({ row }) => formatEntityName(row.original.displayName),
    },
    {
      id: 'level',
      header: 'Tingkat',
      meta: { sortKind: 'grade', align: 'center' },
      cell: ({ row }) =>
        h(Badge, { variant: 'outline' }, () =>
          gradeText(row.original.grade.name),
        ),
    },
    {
      id: 'capacity',
      header: 'Kapasitas',
      accessorKey: 'capacity',
      meta: { align: 'center' },
      cell: ({ row }) => row.original.capacity,
    },
    {
      id: 'supervisor',
      header: 'Wali Kelas',
      meta: { align: 'center' },
      accessorFn: (row) =>
        resolveClassroomSupervisorName(row, actions.activeSemesterId) ?? '-',
      cell: ({ row }) => {
        const name = resolveClassroomSupervisorName(
          row.original,
          actions.activeSemesterId,
        )
        return name ? formatEntityName(name) : '-'
      },
    },
    {
      id: 'isActive',
      header: 'Status',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isActive ? 'default' : 'secondary' },
          () => (row.original.isActive ? 'Aktif' : 'Nonaktif'),
        ),
    },
  ]

  if (actions.showActions !== false) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      cell: ({ row }) => {
        const classroom = row.original
        return h(ActionCell, {
          manageLabel: 'Kelola kelas',
          hideEdit: true,
          hideDelete: actions.canDelete === false,
          deleteTitle: 'Hapus Kelas?',
          deleteDescription:
            'Data kelas ini akan terhapus. Hal ini juga akan memberhentikan status siswa yang ada di dalamnya secara paksa.',
          onManage: () => actions.onManage?.(classroom),
          onDelete: (callbacks: DeleteActionCallbacks) =>
            actions.onDelete?.(classroom, callbacks),
        })
      },
    })
  }

  return columns
}
