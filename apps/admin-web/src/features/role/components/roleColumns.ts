import type { TableColumn } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { Role, RoleUsage } from '../types'
import { roleUsageWarning } from '../utils/roleUsage'

export interface RoleColumnHandlers {
  canUpdate: boolean
  canDelete: boolean
  onEdit: (role: Role) => void
  onDelete: (role: Role) => Promise<void>
  usageOf: (code: string) => RoleUsage | undefined
}

export function createRoleColumns(
  handlers: RoleColumnHandlers,
): TableColumn<Role>[] {
  return [
    {
      accessorKey: 'name',
      header: 'Nama Role',
      meta: { strong: true, mobile: 'title' },
    },
    {
      accessorKey: 'code',
      header: 'Kode Role',
      meta: { mobileLabel: 'Kode Role' },
      cell: ({ row }) =>
        h(Badge, { variant: 'outline' }, () => row.original.code),
    },
    {
      id: 'permissionCount',
      header: 'Hak Akses',
      meta: { align: 'center', mobileLabel: 'Hak Akses' },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: 'secondary' },
          () => `${row.original.permissions.length} izin`,
        ),
    },
    {
      accessorKey: 'description',
      header: 'Deskripsi',
      meta: { mobileLabel: 'Deskripsi' },
      cell: ({ row }) => row.original.description ?? '-',
    },
    {
      accessorKey: 'isSystem',
      header: 'Tipe',
      meta: { align: 'center', mobileLabel: 'Tipe' },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isSystem ? 'default' : 'secondary' },
          () => (row.original.isSystem ? 'Sistem' : 'Kustom'),
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        const role = row.original
        if (!handlers.canUpdate && (!handlers.canDelete || role.isSystem)) {
          return h('span', { class: 'text-xs text-muted-foreground' }, '-')
        }
        return h(ActionCell, {
          hideEdit: !handlers.canUpdate,
          hideDelete: !handlers.canDelete || role.isSystem,
          deleteTitle: 'Hapus Role?',
          deleteDescription: [
            roleUsageWarning(handlers.usageOf(role.code)),
            `Apakah Anda yakin ingin menghapus role ${role.name}? Tindakan ini tidak dapat dibatalkan.`,
          ]
            .filter(Boolean)
            .join(' '),
          onEdit: () => handlers.onEdit(role),
          onDelete: async ({
            closeAlert,
            setLoading,
          }: {
            closeAlert: () => void
            setLoading: (state: boolean) => void
          }) => {
            setLoading(true)
            try {
              await handlers.onDelete(role)
              setLoading(false)
              closeAlert()
            } catch {
              setLoading(false)
            }
          },
        })
      },
    },
  ]
}
