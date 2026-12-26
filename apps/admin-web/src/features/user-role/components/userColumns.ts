import type { TableColumn } from '@mts241alikhlash/ui'
import { formatDateTime } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { RoleSummary, UserAccount } from '../types'
import UserRoleActionCell from './UserRoleActionCell.vue'

export function createUserColumns(
  availableRoles: RoleSummary[],
): TableColumn<UserAccount>[] {
  return [
    {
      accessorKey: 'name',
      header: 'Nama',
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) => row.original.name ?? '-',
    },
    {
      accessorKey: 'username',
      header: 'Username',
      meta: { align: 'left', mobileLabel: 'Username' },
    },
    {
      id: 'roles',
      header: 'Role',
      enableSorting: false,
      meta: { align: 'left', mobileLabel: 'Role' },
      cell: ({ row }) =>
        h(
          'div',
          { class: 'flex flex-wrap gap-1.5' },
          row.original.roles.map((role) =>
            h(Badge, { key: role.id, variant: 'secondary' }, () => role.name),
          ),
        ),
    },
    {
      accessorKey: 'isActive',
      header: 'Status Akun',
      meta: { align: 'center', mobileLabel: 'Status Akun' },
      cell: ({ row }) =>
        h('div', { class: 'flex flex-wrap justify-center gap-1.5' }, [
          h(
            Badge,
            { variant: row.original.isActive ? 'outline' : 'destructive' },
            () => (row.original.isActive ? 'Aktif' : 'Nonaktif'),
          ),
          row.original.lockedUntil
            ? h(Badge, { variant: 'destructive' }, () => 'Terkunci')
            : null,
        ]),
    },
    {
      accessorKey: 'lastLoginAt',
      header: 'Login Terakhir',
      meta: { align: 'left', mobileLabel: 'Login Terakhir' },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'text-sm text-muted-foreground tabular-nums' },
          formatDateTime(row.original.lastLoginAt, { zone: true }),
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(UserRoleActionCell, {
          user: row.original,
          roles: availableRoles,
        }),
    },
  ]
}
