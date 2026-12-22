import type { TableColumn } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { resolveAppLabel } from '@/features/role/constants/permissionLabels'
import type { PermissionCatalogItem } from '../types'

export function createPermissionColumns(): TableColumn<PermissionCatalogItem>[] {
  return [
    {
      accessorKey: 'app',
      header: 'Aplikasi',
      meta: { mobileLabel: 'Aplikasi' },
      cell: ({ row }) =>
        h(Badge, { variant: 'outline' }, () =>
          resolveAppLabel(row.original.app),
        ),
    },
    {
      accessorKey: 'module',
      header: 'Modul',
      meta: { mobileLabel: 'Modul' },
      cell: ({ row }) =>
        h(Badge, { variant: 'secondary' }, () => row.original.module),
    },
    {
      accessorKey: 'code',
      header: 'Kode',
      meta: { strong: true, mobile: 'title' },
      cell: ({ row }) =>
        h(Badge, { variant: 'outline' }, () => row.original.code),
    },
    {
      accessorKey: 'description',
      header: 'Deskripsi',
      meta: { mobileLabel: 'Deskripsi' },
      cell: ({ row }) => row.original.description ?? '-',
    },
  ]
}
