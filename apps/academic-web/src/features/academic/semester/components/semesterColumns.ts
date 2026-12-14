import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { DataTableColumnDef, DeleteActionCallbacks } from '@/shared/table'
import { formatIndonesianDate } from '@/shared/time'
import type { Semester, SemesterColumnActions } from '../types'

export function formatSemesterTypeLabel(name?: string | null): string {
  const upper = name?.toUpperCase()
  if (upper === 'ODD') return 'Ganjil'
  if (upper === 'EVEN') return 'Genap'
  return name ?? '-'
}

export function createSemesterColumns(
  actions: SemesterColumnActions,
): DataTableColumnDef<Semester>[] {
  const columns: DataTableColumnDef<Semester>[] = [
    {
      id: 'academicYear',
      header: 'Tahun Ajaran',
      accessorFn: (row) => row.academicYear.name,
      meta: { align: 'center', strong: true, mobile: 'title' },
    },
    {
      id: 'type',
      header: 'Semester',
      accessorFn: (row) => formatSemesterTypeLabel(row.type.name),
      meta: { align: 'center', mobileLabel: 'Semester' },
    },
    {
      id: 'startDate',
      header: 'Tanggal Mulai',
      accessorKey: 'startDate',
      cell: ({ row }) => formatIndonesianDate(row.original.startDate, 'short'),
      meta: { align: 'center', mobileLabel: 'Tanggal Mulai' },
    },
    {
      id: 'endDate',
      header: 'Tanggal Selesai',
      accessorKey: 'endDate',
      cell: ({ row }) => formatIndonesianDate(row.original.endDate, 'short'),
      meta: { align: 'center', mobileLabel: 'Tanggal Selesai' },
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
        const semester = row.original
        return h(ActionCell, {
          hideEdit: !actions.canUpdate,
          hideDelete: !actions.canDelete,
          editLabel: 'Ubah',
          deleteLabel: 'Hapus',
          deleteTitle: 'Hapus Semester?',
          deleteDescription:
            'Data semester ini akan dihapus secara permanen dan tidak dapat dikembalikan.',
          manageLabel: actions.canUpdate
            ? semester.isActive
              ? 'Nonaktifkan'
              : 'Aktifkan'
            : undefined,
          onEdit: () => actions.onEdit(semester),
          onManage: () => {
            if (semester.isActive) {
              actions.onDeactivate(semester)
            } else {
              actions.onActivate(semester)
            }
          },
          onDelete: (callbacks: DeleteActionCallbacks) => {
            void actions.onDelete(semester, callbacks)
          },
        })
      },
    })
  }

  return columns
}
