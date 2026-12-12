import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { formatDateTimeWib } from '@/shared/format'
import type { TableColumn } from '@/shared/table'
import type { RoleSummary, UserAccount } from '../types'
import UserRoleActionCell from './UserRoleActionCell.vue'

export function createUserColumns(
  availableRoles: RoleSummary[],
): TableColumn<UserAccount>[] {
  return [
    {
      accessorKey: 'identifier',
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
          formatDateTimeWib(row.original.lastLoginAt),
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
