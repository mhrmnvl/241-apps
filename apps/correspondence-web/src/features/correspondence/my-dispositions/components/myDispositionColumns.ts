import { h } from 'vue'
import { Download, Eye } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  DISPOSITION_STATUS_LABELS,
  DISPOSITION_STATUS_VARIANTS,
  formatAgendaNumber,
  INCOMING_URGENCY_LABELS,
  INCOMING_URGENCY_VARIANTS,
} from '@/features/correspondence/incoming/schemas/incomingSchemas'
import { formatGregorianDate } from '@/features/correspondence/outgoing/utils/hijriDate'
import type { TableColumn } from '@/shared/table'
import { hasMyDispositionAttachment } from '../composables/useMyDispositions'
import type { MyDisposition } from '../types'

export interface MyDispositionColumnHandlers {
  canUpdateOwn: boolean
  onOpenDetail: (item: MyDisposition) => void
  onOpenStatus: (item: MyDisposition) => void
  onDownload: (item: MyDisposition) => void
}

function formatAgenda(row: MyDisposition): string {
  return formatAgendaNumber(
    row.incomingLetter.agendaYear,
    row.incomingLetter.agendaNumber,
  )
}

function formatOptionalDate(value: string | null | undefined): string {
  return value ? formatGregorianDate(value) : '-'
}

function buildRowItems(
  row: MyDisposition,
  handlers: MyDispositionColumnHandlers,
) {
  if (!hasMyDispositionAttachment(row)) return []
  return [
    {
      label: 'Lihat Scan',
      icon: Eye,
      onClick: () => handlers.onOpenDetail(row),
    },
    {
      label: 'Unduh Scan',
      icon: Download,
      onClick: () => handlers.onDownload(row),
    },
  ]
}

export function createMyDispositionColumns(
  handlers: MyDispositionColumnHandlers,
): TableColumn<MyDisposition>[] {
  return [
    {
      id: 'agendaNumber',
      header: 'No. Agenda',
      enableSorting: false,
      meta: { mobileLabel: 'No. Agenda', mobileValue: formatAgenda },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, formatAgenda(row.original)),
    },
    {
      id: 'receivedDate',
      header: 'Tgl. Terima',
      enableSorting: false,
      meta: {
        mobileLabel: 'Tgl. Terima',
        mobileValue: (row) =>
          formatGregorianDate(row.incomingLetter.receivedDate),
      },
      cell: ({ row }) =>
        formatGregorianDate(row.original.incomingLetter.receivedDate),
    },
    {
      id: 'originLetterNumber',
      header: 'No. Surat Asal',
      enableSorting: false,
      meta: {
        mobileLabel: 'No. Surat Asal',
        mobileValue: (row) => row.incomingLetter.originLetterNumber,
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          row.original.incomingLetter.originLetterNumber,
        ),
    },
    {
      id: 'subject',
      header: 'Perihal',
      enableSorting: false,
      meta: {
        strong: true,
        truncate: true,
        mobile: 'title',
        title: (row) => row.incomingLetter.subject,
      },
      cell: ({ row }) => row.original.incomingLetter.subject,
    },
    {
      id: 'senderName',
      header: 'Pengirim',
      enableSorting: false,
      meta: {
        mobileLabel: 'Pengirim',
        mobileValue: (row) => row.incomingLetter.senderName,
      },
      cell: ({ row }) => row.original.incomingLetter.senderName,
    },
    {
      id: 'urgency',
      header: 'Sifat',
      enableSorting: false,
      meta: {
        align: 'center',
        mobileLabel: 'Sifat',
        mobileValue: (row) =>
          INCOMING_URGENCY_LABELS[row.incomingLetter.urgency],
      },
      cell: ({ row }) => {
        const urgency = row.original.incomingLetter.urgency
        return h(
          Badge,
          { variant: INCOMING_URGENCY_VARIANTS[urgency] },
          () => INCOMING_URGENCY_LABELS[urgency],
        )
      },
    },
    {
      accessorKey: 'instruction',
      header: 'Instruksi',
      enableSorting: false,
      meta: {
        truncate: true,
        title: (row) => row.instruction,
        mobileLabel: 'Instruksi',
      },
      cell: ({ row }) => row.original.instruction,
    },
    {
      accessorKey: 'dueDate',
      header: 'Tenggat',
      enableSorting: false,
      meta: {
        mobileLabel: 'Tenggat',
        mobileValue: (row) => formatOptionalDate(row.dueDate),
      },
      cell: ({ row }) => formatOptionalDate(row.original.dueDate),
    },
    {
      accessorKey: 'status',
      header: 'Status',
      enableSorting: false,
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row) => DISPOSITION_STATUS_LABELS[row.status],
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: DISPOSITION_STATUS_VARIANTS[row.original.status] },
          () => DISPOSITION_STATUS_LABELS[row.original.status],
        ),
    },
    {
      accessorKey: 'completionNote',
      header: 'Catatan',
      enableSorting: false,
      meta: {
        truncate: true,
        title: (row) => row.completionNote ?? '-',
        mobileLabel: 'Catatan',
        mobileValue: (row) => row.completionNote ?? '-',
      },
      cell: ({ row }) => row.original.completionNote || '-',
    },
    {
      accessorKey: 'completedAt',
      header: 'Selesai',
      enableSorting: false,
      meta: {
        mobileLabel: 'Selesai',
        mobileValue: (row) => formatOptionalDate(row.completedAt),
      },
      cell: ({ row }) => formatOptionalDate(row.original.completedAt),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          'data-testid': 'my-disposition-actions-cell',
          'data-disposition-id': row.original.id,
          viewLabel: 'Detail',
          editLabel: 'Ubah Status',
          hideEdit: !handlers.canUpdateOwn,
          hideDelete: true,
          items: buildRowItems(row.original, handlers),
          onView: () => handlers.onOpenDetail(row.original),
          onEdit: () => handlers.onOpenStatus(row.original),
        }),
    },
  ]
}
