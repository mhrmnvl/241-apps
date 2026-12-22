import type { TableColumn } from '@mts241alikhlash/ui'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  ACQUISITION_SOURCE_LABELS,
  COPY_CONDITION_LABELS,
  COPY_STATUS_LABELS,
  COPY_STATUS_VARIANTS,
} from '@/shared/labels'
import type { BookCopy } from '../types'

export interface CopyColumnHandlers {
  canManage: boolean
  onEdit: (copy: BookCopy) => void
  onDelete: (copy: BookCopy) => Promise<void>
}

export function createCopyColumns(
  handlers: CopyColumnHandlers,
): TableColumn<BookCopy>[] {
  const columns: TableColumn<BookCopy>[] = [
    {
      accessorKey: 'copyCode',
      header: 'Kode Eksemplar',
      meta: { strong: true, mobile: 'title' },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.copyCode),
    },
    {
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row) => COPY_STATUS_LABELS[row.status],
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: COPY_STATUS_VARIANTS[row.original.status] },
          () => COPY_STATUS_LABELS[row.original.status],
        ),
    },
    {
      accessorKey: 'condition',
      header: 'Kondisi',
      meta: {
        align: 'center',
        mobileLabel: 'Kondisi',
        mobileValue: (row) => COPY_CONDITION_LABELS[row.condition],
      },
      cell: ({ row }) => COPY_CONDITION_LABELS[row.original.condition],
    },
    {
      accessorKey: 'acquisitionSource',
      header: 'Sumber Perolehan',
      meta: {
        mobileLabel: 'Sumber',
        mobileValue: (row) => ACQUISITION_SOURCE_LABELS[row.acquisitionSource],
      },
      cell: ({ row }) =>
        ACQUISITION_SOURCE_LABELS[row.original.acquisitionSource],
    },
    {
      accessorKey: 'acquiredAt',
      header: 'Tanggal Masuk',
      meta: {
        mobileLabel: 'Tanggal Masuk',
        mobileValue: (row) => formatDate(row.acquiredAt),
      },
      cell: ({ row }) => formatDate(row.original.acquiredAt),
    },
    {
      accessorKey: 'notes',
      header: 'Catatan',
      meta: {
        mobileLabel: 'Catatan',
        mobileValue: (row) => row.notes ?? '-',
      },
      cell: ({ row }) => row.original.notes ?? '-',
    },
  ]

  if (handlers.canManage) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          editLabel: 'Ubah',
          deleteLabel: 'Hapus',
          deleteTitle: `Hapus eksemplar ${row.original.copyCode}?`,
          deleteDescription:
            'Eksemplar yang sedang dipinjam tidak dapat dihapus.',
          hideEdit: row.original.status === 'BORROWED',
          hideDelete: row.original.status === 'BORROWED',
          onEdit: () => handlers.onEdit(row.original),
          onDelete: async ({
            closeAlert,
            setLoading,
          }: {
            closeAlert: () => void
            setLoading: (state: boolean) => void
          }) => {
            setLoading(true)
            try {
              await handlers.onDelete(row.original)
              setLoading(false)
              closeAlert()
            } catch {
              setLoading(false)
            }
          },
        }),
    })
  }

  return columns
}
