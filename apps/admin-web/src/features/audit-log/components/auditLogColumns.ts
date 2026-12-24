import type { TableColumn } from '@mts241alikhlash/ui'
import { formatDateTime } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import type { AuditLog } from '../types'

export type ActionBadgeVariant =
  'default' | 'outline' | 'destructive' | 'secondary'

export function getActionBadgeVariant(action: string): ActionBadgeVariant {
  const lower = action.toLowerCase()
  if (
    lower.includes('create') ||
    lower.includes('store') ||
    lower.includes('add')
  ) {
    return 'default'
  }
  if (
    lower.includes('update') ||
    lower.includes('edit') ||
    lower.includes('patch')
  ) {
    return 'outline'
  }
  if (
    lower.includes('delete') ||
    lower.includes('destroy') ||
    lower.includes('remove')
  ) {
    return 'destructive'
  }
  return 'secondary'
}

export function formatShortUserId(userId?: string | null): string {
  if (!userId) return 'Sistem'
  if (userId.length <= 14) return userId
  return `${userId.slice(0, 8)}…`
}

interface AuditLogColumnOptions {
  getPage: () => number
  getLimit: () => number
  onSelect: (log: AuditLog) => void
}

export function createAuditLogColumns(
  options: AuditLogColumnOptions,
): TableColumn<AuditLog>[] {
  return [
    {
      id: 'no',
      header: 'No',
      enableSorting: false,
      cell: ({ row }) =>
        (options.getPage() - 1) * options.getLimit() + row.index + 1,
    },
    {
      accessorKey: 'createdAt',
      header: 'Waktu',
      cell: ({ row }) => formatDateTime(row.original.createdAt, { zone: true }),
    },
    {
      id: 'userId',
      header: 'Pengguna',
      cell: ({ row }) => {
        const { userId, username } = row.original
        if (username) return username
        if (!userId) {
          return h('span', { class: 'text-muted-foreground' }, 'Sistem')
        }
        return h(
          'span',
          {
            class: 'font-mono text-xs',
            title: userId,
          },
          formatShortUserId(userId),
        )
      },
    },
    {
      accessorKey: 'action',
      header: 'Aksi',
      cell: ({ row }) =>
        h(
          Badge,
          {
            variant: getActionBadgeVariant(row.original.action),
            class: 'font-medium',
          },
          () => row.original.action,
        ),
    },
    {
      accessorKey: 'resource',
      header: 'Modul / Entitas',
      cell: ({ row }) =>
        h(
          Badge,
          {
            variant: 'secondary',
            class: 'border',
          },
          () => row.original.resource,
        ),
    },
    {
      accessorKey: 'ipAddress',
      header: 'IP Address',
      cell: ({ row }) => row.original.ipAddress ?? '-',
    },
    {
      id: 'actions',
      header: 'Opsi',
      enableSorting: false,
      cell: ({ row }) =>
        h(
          Button,
          {
            type: 'button',
            variant: 'ghost',
            size: 'sm',
            onClick: () => options.onSelect(row.original),
          },
          () => 'Detail',
        ),
    },
  ]
}
