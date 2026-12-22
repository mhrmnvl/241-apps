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
      accessorKey: 'username',
      header: 'Username',
      meta: { align: 'left', strong: true, mobile: 'title' },
    },
    {
      accessorKey: 'isActive',
      header: 'Status Akun',
      meta: { align: 'center', mobileLabel: 'Status Akun' },
      cell: ({ row }) =>
        h(
          'div',
          { class: 'flex justify-center' },
          h(
            Badge,
            { variant: row.original.isActive ? 'outline' : 'destructive' },
            () => (row.original.isActive ? 'Aktif' : 'Nonaktif'),
          ),
        ),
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
      header: 'Opsi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          'div',
          { class: 'flex justify-center' },
          h(UserRoleActionCell, {
            user: row.original,
            roles: availableRoles,
          }),
        ),
    },
  ]
}
