import { h } from 'vue'
import { KeyRound } from '@lucide/vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { formatRelativeSeenAt, isDeviceStale } from '@/shared/date'
import type { GateDevice } from '../types'

export function createDeviceColumns(
  canUpdate: boolean,
  onRotateToken: (device: GateDevice) => void,
): DataTableColumnDef<GateDevice>[] {
  const columns: DataTableColumnDef<GateDevice>[] = [
    {
      id: 'name',
      header: 'Nama Gerbang',
      meta: { align: 'left' },
      cell: ({ row }) => h('span', { class: 'font-medium' }, row.original.name),
    },
    {
      id: 'location',
      header: 'Lokasi',
      meta: { align: 'left' },
      cell: ({ row }) => row.original.location ?? '-',
    },
    {
      id: 'lastSeenAt',
      header: 'Terakhir Aktif',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const stale = isDeviceStale(row.original.lastSeenAt)
        return h(
          'span',
          { class: stale ? 'font-medium text-warning' : 'text-foreground' },
          formatRelativeSeenAt(row.original.lastSeenAt),
        )
      },
    },
    {
      id: 'isActive',
      header: 'Status',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isActive ? 'default' : 'secondary' },
          () => (row.original.isActive ? 'Aktif' : 'Nonaktif'),
        ),
    },
  ]

  if (canUpdate) {
    columns.push({
      id: 'actions',
      header: 'Opsi',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const device = row.original
        return h(
          Button,
          {
            size: 'sm',
            variant: 'outline',
            onClick: () => onRotateToken(device),
          },
          () => [
            h(KeyRound, { class: 'mr-1.5 size-4' }),
            'Terbitkan Token Baru',
          ],
        )
      },
    })
  }

  return columns
}
