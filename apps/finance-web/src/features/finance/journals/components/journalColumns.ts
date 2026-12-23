import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { RotateCcw } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  JOURNAL_SOURCE_TYPE_LABELS,
  JOURNAL_STATUS_LABELS,
  SUBLEDGER_REVERSAL_BLOCKED_SOURCES,
} from '../../shared/config'
import { computeDebitCreditTotals } from '../../shared/format'
import type { JournalEntryItem, TableColumn } from '../../shared/types'

export function isJournalReversalBlocked(entry: JournalEntryItem): boolean {
  return (
    entry.status === 'REVERSED' ||
    Boolean(entry.reversedByEntryId) ||
    SUBLEDGER_REVERSAL_BLOCKED_SOURCES.has(entry.sourceType)
  )
}

export function createJournalColumns(options: {
  canManage: boolean
  onView: (row: JournalEntryItem) => void
  onReverse: (row: JournalEntryItem) => void
}): TableColumn<JournalEntryItem>[] {
  return [
    {
      id: 'entryNumber',
      accessorKey: 'entryNumber',
      header: 'No. Jurnal',
      meta: { strong: true, mobile: 'title', sortable: true },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.entryNumber),
    },
    {
      id: 'entryDate',
      accessorKey: 'entryDate',
      header: 'Tanggal',
      meta: {
        sortable: true,
        mobileLabel: 'Tanggal',
        mobileValue: (row: JournalEntryItem) => formatDate(row.entryDate),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
          formatDate(row.original.entryDate),
        ),
    },
    {
      id: 'sourceType',
      accessorKey: 'sourceType',
      header: 'Sumber',
      meta: {
        mobileLabel: 'Sumber',
        mobileValue: (row: JournalEntryItem) =>
          JOURNAL_SOURCE_TYPE_LABELS[row.sourceType],
      },
      cell: ({ row }) => JOURNAL_SOURCE_TYPE_LABELS[row.original.sourceType],
    },
    {
      id: 'description',
      accessorKey: 'description',
      header: 'Uraian',
      meta: {
        truncate: true,
        mobileLabel: 'Uraian',
        mobileValue: (row: JournalEntryItem) => row.description,
      },
      cell: ({ row }) => row.original.description,
    },
    {
      id: 'totalAmount',
      header: 'Nominal',
      meta: {
        align: 'right',
        mobileLabel: 'Nominal',
        mobileValue: (row: JournalEntryItem) =>
          formatRupiah(computeDebitCreditTotals(row.lines).totalDebit),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium tabular-nums whitespace-nowrap' },
          formatRupiah(computeDebitCreditTotals(row.original.lines).totalDebit),
        ),
    },
    {
      id: 'status',
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: JournalEntryItem) =>
          JOURNAL_STATUS_LABELS[row.status],
      },
      cell: ({ row }) =>
        h(
          Badge,
          {
            variant: row.original.status === 'POSTED' ? 'success' : 'secondary',
          },
          () => JOURNAL_STATUS_LABELS[row.original.status],
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const entry = row.original
        return h(ActionCell, {
          'data-journal-id': entry.id,
          viewLabel: 'Detail',
          hideEdit: true,
          hideDelete: true,
          items: options.canManage
            ? [
                {
                  label: 'Balik Jurnal',
                  icon: RotateCcw,
                  destructive: true,
                  disabled: isJournalReversalBlocked(entry),
                  onClick: () => options.onReverse(entry),
                },
              ]
            : [],
          onView: () => options.onView(entry),
        })
      },
    },
  ]
}
