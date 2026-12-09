import { h } from 'vue'
import { Download } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { formatGregorianDate } from '@/features/correspondence/outgoing/utils/hijriDate'
import { type RowDeleteContext, runRowDelete } from '@/shared/api/rowDelete'
import type { TableColumn } from '@/shared/table'
import {
  formatAgendaNumber,
  INCOMING_URGENCY_LABELS,
  INCOMING_URGENCY_VARIANTS,
  summarizeDispositionStatus,
} from '../schemas/incomingSchemas'
import type { IncomingLetter } from '../types'

export interface IncomingColumnHandlers {
  canUpdate: boolean
  canDelete: boolean
  onOpen: (letter: IncomingLetter) => void
  onEdit: (letter: IncomingLetter) => void
  onDownload: (letter: IncomingLetter) => void
  onDelete: (letter: IncomingLetter) => Promise<void>
}

function buildRowItems(
  row: IncomingLetter,
  onDownload: (letter: IncomingLetter) => void,
) {
  const items: {
    label: string
    icon?: typeof Download
    onClick: () => void
  }[] = []
  if (row.fileStorageKey) {
    items.push({
      label: 'Unduh Scan',
      icon: Download,
      onClick: () => onDownload(row),
    })
  }
  return items
}

export function createIncomingColumns(
  handlers: IncomingColumnHandlers,
): TableColumn<IncomingLetter>[] {
  return [
    {
      id: 'agendaNumber',
      accessorKey: 'agendaNumber',
      header: 'No. Agenda',
      meta: {
        sortable: true,
        mobileLabel: 'No. Agenda',
        mobileValue: (row) =>
          formatAgendaNumber(row.agendaYear, row.agendaNumber),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          formatAgendaNumber(
            row.original.agendaYear,
            row.original.agendaNumber,
          ),
        ),
    },
    {
      id: 'receivedDate',
      accessorKey: 'receivedDate',
      header: 'Tgl. Terima',
      meta: {
        sortable: true,
        mobileLabel: 'Tgl. Terima',
        mobileValue: (row) => formatGregorianDate(row.receivedDate),
      },
      cell: ({ row }) => formatGregorianDate(row.original.receivedDate),
    },
    {
      accessorKey: 'originLetterNumber',
      header: 'Nomor Surat Asal',
      enableSorting: false,
      meta: {
        mobileLabel: 'Nomor Surat Asal',
        mobileValue: (row) => row.originLetterNumber,
      },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.originLetterNumber),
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
      cell: ({ row }) => row.original.subject,
    },
    {
      accessorKey: 'senderName',
      header: 'Pengirim',
      enableSorting: false,
      meta: { mobileLabel: 'Pengirim' },
    },
    {
      accessorKey: 'urgency',
      header: 'Sifat',
      enableSorting: false,
      meta: {
        align: 'center',
        mobileLabel: 'Sifat',
        mobileValue: (row) => INCOMING_URGENCY_LABELS[row.urgency],
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: INCOMING_URGENCY_VARIANTS[row.original.urgency] },
          () => INCOMING_URGENCY_LABELS[row.original.urgency],
        ),
    },
    {
      id: 'dispositions',
      header: 'Disposisi',
      enableSorting: false,
      meta: {
        align: 'center',
        mobileLabel: 'Disposisi',
        mobileValue: (row) =>
          summarizeDispositionStatus(row.dispositions).label,
      },
      cell: ({ row }) => {
        const summary = summarizeDispositionStatus(row.original.dispositions)
        return h(Badge, { variant: summary.variant }, () => summary.label)
      },
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          'data-testid': 'incoming-actions-cell',
          'data-letter-id': row.original.id,
          viewLabel: 'Detail',
          editLabel: 'Ubah',
          hideEdit: !handlers.canUpdate,
          hideDelete: !handlers.canDelete,
          deleteLabel: 'Hapus',
          deleteTitle: `Hapus Surat Masuk ${row.original.subject}?`,
          deleteDescription:
            'Surat masuk beserta disposisinya akan dihapus dan tidak dapat dipulihkan.',
          items: buildRowItems(row.original, handlers.onDownload),
          onView: () => handlers.onOpen(row.original),
          onEdit: () => handlers.onEdit(row.original),
          onDelete: (ctx: RowDeleteContext) =>
            runRowDelete(() => handlers.onDelete(row.original), ctx),
        }),
    },
  ]
}
