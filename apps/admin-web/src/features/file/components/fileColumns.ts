import {
  ActionCell,
  confirmedDelete,
  type TableColumn,
} from '@mts241alikhlash/ui'
import { formatBytes } from '@mts241alikhlash/web-shared/utils/format'
import { Download } from '@lucide/vue'
import { h } from 'vue'
import type { FileItem } from '../types'

function fileType(mimeType: string): string {
  return (mimeType.split('/')[1] ?? mimeType).toUpperCase()
}

function deleteColumn(
  onDelete: (file: FileItem) => Promise<void>,
): TableColumn<FileItem> {
  return {
    id: 'actions',
    header: 'Aksi',
    enableSorting: false,
    meta: { align: 'center' },
    cell: ({ row }) =>
      h(ActionCell, {
        hideEdit: true,
        deleteTitle: 'Hapus Berkas?',
        deleteDescription: `Apakah Anda yakin ingin menghapus berkas “${row.original.originalName}” secara permanen?`,
        onDelete: confirmedDelete(() => onDelete(row.original)),
      }),
  }
}

export function createFileColumns(options: {
  canDelete: boolean
  onDelete: (file: FileItem) => Promise<void>
}): TableColumn<FileItem>[] {
  return [
    {
      accessorKey: 'originalName',
      header: 'Nama Berkas',
      meta: { strong: true, mobile: 'title' },
      cell: ({ row }) =>
        h(
          'a',
          {
            href: row.original.url,
            target: '_blank',
            rel: 'noopener noreferrer',
            'aria-label': `Unduh ${row.original.originalName}`,
            class: 'inline-flex items-center gap-1.5 hover:underline',
          },
          [
            h(Download, {
              class: 'size-3.5 shrink-0 text-muted-foreground',
              'aria-hidden': 'true',
            }),
            row.original.originalName,
          ],
        ),
    },
    {
      accessorKey: 'mimeType',
      header: 'Jenis',
      cell: ({ row }) => fileType(row.original.mimeType),
    },
    {
      accessorKey: 'sizeBytes',
      header: 'Ukuran',
      cell: ({ row }) => formatBytes(row.original.sizeBytes),
    },
    ...(options.canDelete ? [deleteColumn(options.onDelete)] : []),
  ]
}
