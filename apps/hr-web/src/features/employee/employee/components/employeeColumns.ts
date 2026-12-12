import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { DeleteActionCallbacks } from '@/shared/table'
import type { Employee } from '../types'
import { getPrimaryPosition } from '../utils'

export interface EmployeeColumnActions {
  canUpdate: boolean
  canDelete: boolean
  onViewDetail: (employee: Employee) => void
  onEdit: (employee: Employee) => void
  onDelete: (
    employee: Employee,
    callbacks: DeleteActionCallbacks,
  ) => Promise<void>
}

function statusBadge(isActive: boolean) {
  return h(Badge, { variant: isActive ? 'default' : 'secondary' }, () =>
    isActive ? 'Aktif' : 'Nonaktif',
  )
}

export function createEmployeeColumns(
  actions: EmployeeColumnActions,
): DataTableColumnDef<Employee>[] {
  return [
    {
      id: 'nik',
      header: 'NIK',
      meta: { align: 'center' },
      cell: ({ row }) => row.original.user?.profile?.nik ?? '-',
      accessorFn: (row) => row.user?.profile?.nik,
    },
    {
      id: 'name',
      header: 'Nama Lengkap',
      meta: { align: 'left' },
      cell: ({ row }) => row.original.user?.profile?.name ?? '-',
      accessorFn: (row) => row.user?.profile?.name,
    },
    {
      id: 'gender',
      header: 'L/P',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const g = row.original.user?.profile?.gender?.toLowerCase()
        return g === 'male' ? 'L' : g === 'female' ? 'P' : '-'
      },
    },
    {
      id: 'position',
      header: 'Jabatan',
      meta: { align: 'center' },
      cell: ({ row }) => getPrimaryPosition(row.original),
    },
    {
      id: 'employmentType',
      header: 'Status Kepegawaian',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: 'outline' },
          () => row.original.employmentType?.name ?? '-',
        ),
    },
    {
      id: 'status',
      header: 'Status',
      meta: { align: 'center' },
      cell: ({ row }) => statusBadge(row.original.user?.isActive ?? false),
    },
    {
      id: 'actions',
      header: 'Opsi',
      cell: ({ row }) => {
        const employee = row.original
        return h(ActionCell, {
          viewLabel: 'Lihat Detail',
          editLabel: 'Edit Data',
          hideEdit: !actions.canUpdate,
          hideDelete: !actions.canDelete,
          deleteTitle: 'Hapus Pegawai?',
          deleteDescription: `Yakin ingin menghapus data guru "${employee.user?.profile?.name ?? ''}"? Tindakan ini tidak dapat dibatalkan.`,
          onView: () => actions.onViewDetail(employee),
          onEdit: () => actions.onEdit(employee),
          onDelete: (callbacks: DeleteActionCallbacks) =>
            actions.onDelete(employee, callbacks),
        })
      },
    },
  ]
}
