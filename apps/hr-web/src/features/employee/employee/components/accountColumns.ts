import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { DeleteActionCallbacks } from '@/shared/table'
import type { Employee } from '../types'
import { getPrimaryPosition } from '../utils'

export interface EmployeeAccountColumnActions {
  canUpdate: boolean
  canDelete: boolean
  onToggleActive: (employee: Employee, nextActive: boolean) => Promise<void>
  onDelete: (
    employee: Employee,
    callbacks: DeleteActionCallbacks,
  ) => Promise<void>
}

export function createAccountColumns(
  actions: EmployeeAccountColumnActions,
): DataTableColumnDef<Employee>[] {
  const columns: DataTableColumnDef<Employee>[] = [
    {
      id: 'name',
      header: 'Nama Lengkap',
      meta: { align: 'left' },
      cell: ({ row }) => row.original.user?.profile?.name ?? '-',
    },
    {
      id: 'identifier',
      header: 'Username',
      cell: ({ row }) => row.original.user?.identifier ?? '-',
    },
    {
      id: 'position',
      header: 'Jabatan Utama',
      meta: { align: 'center' },
      cell: ({ row }) => getPrimaryPosition(row.original),
    },
    {
      id: 'status',
      header: 'Status Akun',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const isActive = row.original.user?.isActive ?? false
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
      cell: ({ row }) => {
        const employee = row.original
        const isActive = employee.user?.isActive ?? false
        return h(ActionCell, {
          hideEdit: true,
          hideDelete: !actions.canDelete,
          manageLabel: actions.canUpdate
            ? isActive
              ? 'Nonaktifkan'
              : 'Aktifkan'
            : undefined,
          deleteTitle: 'Hapus Akun Pegawai?',
          deleteDescription: `Yakin ingin menghapus akun "${employee.user?.identifier ?? ''}"? Tindakan ini tidak dapat dibatalkan.`,
          onManage: actions.canUpdate
            ? () => void actions.onToggleActive(employee, !isActive)
            : undefined,
          onDelete: (callbacks: DeleteActionCallbacks) =>
            actions.onDelete(employee, callbacks),
        })
      },
    })
  }

  return columns
}
