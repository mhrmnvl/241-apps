import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
} from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { formatEntityName } from '@mts241alikhlash/web-shared/utils/utils'
import type { AcademicYear, AcademicYearColumnActions } from '../types'

export function createAcademicYearColumns(
  actions: AcademicYearColumnActions,
): DataTableColumnDef<AcademicYear>[] {
  const columns: DataTableColumnDef<AcademicYear>[] = [
    {
      id: 'name',
      header: 'Tahun Ajaran',
      accessorKey: 'name',
      meta: { align: 'center', strong: true, mobile: 'title' },
      cell: ({ row }) => formatEntityName(row.original.name),
    },
    {
      id: 'startYear',
      header: 'Tahun Dimulai',
      accessorKey: 'startYear',
      meta: { align: 'center', mobileLabel: 'Tahun Dimulai' },
      cell: ({ row }) => String(row.original.startYear),
    },
    {
      id: 'isActive',
      header: 'Status',
      meta: { align: 'center', mobileLabel: 'Status' },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isActive ? 'default' : 'secondary' },
          () => (row.original.isActive ? 'Aktif' : 'Nonaktif'),
        ),
    },
  ]

  if (actions.showActions) {
    columns.push({
      id: 'actions',
      header: 'Opsi',
      enableSorting: false,
      enableHiding: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        const academicYear = row.original
        return h(ActionCell, {
          hideEdit: !actions.canUpdate,
          hideDelete: !actions.canDelete,
          editLabel: 'Ubah',
          deleteLabel: 'Hapus',
          deleteTitle: 'Hapus Tahun Ajaran?',
          deleteDescription:
            'Data tahun ajaran ini akan dihapus secara permanen dan tidak dapat dikembalikan.',
          manageLabel: actions.canUpdate
            ? academicYear.isActive
              ? 'Nonaktifkan'
              : 'Aktifkan'
            : undefined,
          onEdit: () => actions.onEdit(academicYear),
          onManage: () => {
            if (academicYear.isActive) {
              actions.onDeactivate(academicYear)
            } else {
              actions.onActivate(academicYear)
            }
          },
          onDelete: (callbacks: DeleteActionCallbacks) => {
            void actions.onDelete(academicYear, callbacks)
          },
        })
      },
    })
  }

  return columns
}
