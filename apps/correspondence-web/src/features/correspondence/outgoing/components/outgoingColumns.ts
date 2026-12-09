import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { type RowDeleteContext, runRowDelete } from '@/shared/api/rowDelete'
import type { TableColumn } from '@/shared/table'
import {
  OUTGOING_STATUS_LABELS,
  OUTGOING_STATUS_VARIANTS,
} from '../schemas/outgoingSchemas'
import type { OutgoingLetter } from '../types'
import { formatGregorianDate } from '../utils/hijriDate'
import {
  type OutgoingRowActionHandlers,
  buildOutgoingRowActions,
} from './outgoingRowActions'

export interface OutgoingColumnHandlers extends OutgoingRowActionHandlers {
  canDelete: boolean
  categoryLabel: (categoryId: string) => string
  onOpen: (letter: OutgoingLetter) => void
  onDelete: (letter: OutgoingLetter) => Promise<void>
}

export function createOutgoingColumns(
  handlers: OutgoingColumnHandlers,
): TableColumn<OutgoingLetter>[] {
  return [
    {
      id: 'letterNumber',
      accessorKey: 'letterNumber',
      header: 'Nomor Surat',
      meta: {
        sortable: true,
        mobileLabel: 'Nomor Surat',
        mobileValue: (row) => row.letterNumber || 'Belum Terbit',
      },
      cell: ({ row }) =>
        row.original.letterNumber
          ? h('span', { class: 'tabular-nums' }, row.original.letterNumber)
          : h('span', { class: 'text-muted-foreground' }, 'Belum Terbit'),
    },
    {
      id: 'letterDate',
      accessorKey: 'letterDate',
      header: 'Tanggal',
      meta: {
        sortable: true,
        mobileLabel: 'Tanggal',
        mobileValue: (row) => formatGregorianDate(row.letterDate),
      },
      cell: ({ row }) => formatGregorianDate(row.original.letterDate),
    },
    {
      accessorKey: 'subject',
      header: 'Perihal',
      enableSorting: false,
      meta: {
        strong: true,
        truncate: true,
        mobile: 'title',
        title: (row) => row.subject,
      },
      cell: ({ row }) => row.original.subject || '(Tanpa Perihal)',
    },
    {
      id: 'category',
      accessorFn: (row) => handlers.categoryLabel(row.categoryId),
      header: 'Kategori',
      enableSorting: false,
      meta: {
        mobileLabel: 'Kategori',
        mobileValue: (row) => handlers.categoryLabel(row.categoryId),
      },
    },
    {
      accessorKey: 'recipientSummary',
      header: 'Tujuan',
      enableSorting: false,
      meta: {
        mobileLabel: 'Tujuan',
        mobileValue: (row) => row.recipientSummary || '-',
      },
      cell: ({ row }) => row.original.recipientSummary || '-',
    },
    {
      accessorKey: 'status',
      header: 'Status',
      enableSorting: false,
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row) => OUTGOING_STATUS_LABELS[row.status],
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: OUTGOING_STATUS_VARIANTS[row.original.status] },
          () => OUTGOING_STATUS_LABELS[row.original.status],
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        const canEditRow =
          handlers.canUpdate &&
          (row.original.status === 'DRAFT' ||
            row.original.status === 'RESERVED')
        const canDeleteRow =
          handlers.canDelete && row.original.status === 'DRAFT'
        return h(ActionCell, {
          'data-testid': 'outgoing-actions-cell',
          'data-letter-id': row.original.id,
          editLabel: 'Ubah',
          viewLabel: canEditRow ? undefined : 'Detail',
          hideEdit: !canEditRow,
          hideDelete: !canDeleteRow,
          deleteLabel: 'Hapus',
          deleteTitle: `Hapus Draf ${row.original.subject || 'Surat'}?`,
          deleteDescription:
            'Draf surat keluar ini akan dihapus dan tidak dapat dipulihkan.',
          items: buildOutgoingRowActions(row.original, handlers),
          onView: () => handlers.onOpen(row.original),
          onEdit: () => handlers.onOpen(row.original),
          onDelete: (ctx: RowDeleteContext) =>
            runRowDelete(() => handlers.onDelete(row.original), ctx),
        })
      },
    },
  ]
}
