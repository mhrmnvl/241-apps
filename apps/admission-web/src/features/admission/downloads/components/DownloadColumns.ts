import type { TableColumn } from '@mts241alikhlash/ui'
import { formatBytes } from '@mts241alikhlash/web-shared/utils/format'
import { ChevronDown, ChevronUp } from '@lucide/vue'
import { ActionCell, confirmedDelete } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { h } from 'vue'
import type { DownloadAdminDto } from '../types'

interface DownloadColumnCallbacks {
  total: number
  canUpdate: boolean
  canDelete: boolean
  onMove: (index: number, step: -1 | 1) => void
  onEdit: (item: DownloadAdminDto) => void
  onDelete: (item: DownloadAdminDto) => Promise<void>
}

export function buildDownloadColumns(
  cb: DownloadColumnCallbacks,
): TableColumn<DownloadAdminDto>[] {
  return [
    ...(cb.canUpdate
      ? [
          {
            id: 'order',
            header: 'Urutan',
            enableSorting: false,
            cell: ({
              row,
            }: {
              row: { original: DownloadAdminDto; index: number }
            }) =>
              h('div', { class: 'flex gap-1' }, [
                h(
                  Button,
                  {
                    variant: 'outline',
                    size: 'icon',
                    disabled: row.index === 0,
                    'aria-label': `Naikkan ${row.original.title}`,
                    onClick: () => cb.onMove(row.index, -1),
                  },
                  () => h(ChevronUp, { class: 'size-4' }),
                ),
                h(
                  Button,
                  {
                    variant: 'outline',
                    size: 'icon',
                    disabled: row.index === cb.total - 1,
                    'aria-label': `Turunkan ${row.original.title}`,
                    onClick: () => cb.onMove(row.index, 1),
                  },
                  () => h(ChevronDown, { class: 'size-4' }),
                ),
              ]),
          },
        ]
      : []),
    {
      accessorKey: 'title',
      header: 'Judul',
      meta: { strong: true },
      cell: ({ row }) =>
        h('div', { class: 'space-y-0.5' }, [
          h('p', {}, row.original.title),
          row.original.description
            ? h(
                'p',
                { class: 'text-xs text-muted-foreground' },
                row.original.description,
              )
            : null,
        ]),
    },
    {
      id: 'file',
      header: 'Berkas',
      cell: ({ row }) =>
        h(
          'span',
          { class: 'text-muted-foreground' },
          `${row.original.fileName} · ${formatBytes(row.original.sizeBytes)}`,
        ),
    },
    {
      id: 'isActive',
      header: 'Status',
      meta: {
        align: 'center',
        mobileValue: (row) => (row.isActive ? 'Aktif' : 'Nonaktif'),
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isActive ? 'default' : 'secondary' },
          () => (row.original.isActive ? 'Aktif' : 'Nonaktif'),
        ),
    },
    ...(cb.canUpdate || cb.canDelete
      ? [
          {
            id: 'actions',
            header: 'Aksi',
            enableSorting: false,
            cell: ({ row }: { row: { original: DownloadAdminDto } }) =>
              h(ActionCell, {
                hideEdit: !cb.canUpdate,
                hideDelete: !cb.canDelete,
                onEdit: () => cb.onEdit(row.original),
                deleteTitle: 'Hapus berkas?',
                deleteDescription: `Berkas “${row.original.title}” akan dihapus permanen dan tidak bisa diunduh lagi dari halaman depan.`,
                onDelete: confirmedDelete(() => cb.onDelete(row.original)),
              }),
          },
        ]
      : []),
  ]
}
