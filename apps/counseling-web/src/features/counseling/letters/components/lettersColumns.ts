import type { TableColumn } from '@mts241alikhlash/ui'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { RouterLink } from 'vue-router'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  LETTER_STATUS_LABELS,
  LETTER_STATUS_VARIANTS,
  LETTER_TYPE_LABELS,
} from '@/shared/labels'
import type { LetterSummary } from '../types'
import { renderLetterActions } from './letterActionCell'

export interface LetterColumnHandlers {
  canUpdate: boolean
  canDelete: boolean
  onView: (letter: LetterSummary) => void
  onEdit: (letter: LetterSummary) => void
  onPrint: (letter: LetterSummary) => void
  onDelete: (letter: LetterSummary) => Promise<boolean>
}

export function createLetterColumns(
  handlers: LetterColumnHandlers,
): TableColumn<LetterSummary>[] {
  return [
    {
      accessorKey: 'letterDate',
      header: 'Tanggal',
      meta: {
        sortable: true,
        mobileLabel: 'Tanggal',
        mobileValue: (row) => formatDate(row.letterDate),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          formatDate(row.original.letterDate),
        ),
    },
    {
      accessorKey: 'letterNumber',
      header: 'Nomor Surat',
      meta: {
        sortable: true,
        mobileLabel: 'Nomor Surat',
        mobileValue: (row) => row.letterNumber ?? 'Belum Bernomor (Draf)',
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium tabular-nums' },
          row.original.letterNumber ?? 'Belum Bernomor',
        ),
    },
    {
      accessorKey: 'subject',
      header: 'Jenis & Perihal',
      enableSorting: false,
      meta: { strong: true, mobile: 'title' },
      cell: ({ row }) =>
        h('div', { class: 'flex flex-col gap-0.5' }, [
          h(
            'span',
            { class: 'line-clamp-1 font-medium' },
            row.original.subject,
          ),
          h(
            'span',
            { class: 'text-xs text-muted-foreground' },
            [
              LETTER_TYPE_LABELS[row.original.letterType],
              row.original.warningLevel
                ? `SP ${row.original.warningLevel}`
                : null,
            ]
              .filter(Boolean)
              .join(' · '),
          ),
        ]),
    },
    {
      accessorKey: 'studentName',
      header: 'Subjek / Penerima',
      enableSorting: false,
      meta: { mobileLabel: 'Subjek' },
      cell: ({ row }) => {
        const s = row.original
        if (s.studentId && s.studentName) {
          return h('div', { class: 'flex flex-col gap-0.5' }, [
            h(
              RouterLink,
              {
                to: `/students/${s.studentId}`,
                class: 'font-medium text-primary hover:underline',
              },
              () => s.studentName,
            ),
            h(
              'span',
              { class: 'text-xs text-muted-foreground tabular-nums' },
              [s.studentNis ? `NIS ${s.studentNis}` : null, s.classroomName]
                .filter(Boolean)
                .join(' · ') || '-',
            ),
          ])
        }
        return h(
          'span',
          { class: 'text-sm' },
          s.recipientName ||
            (s.subjectCount > 0 ? `${s.subjectCount} peserta` : '-'),
        )
      },
    },
    {
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        sortable: true,
        mobileLabel: 'Status',
        mobileValue: (row) => LETTER_STATUS_LABELS[row.status],
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: LETTER_STATUS_VARIANTS[row.original.status] },
          () => LETTER_STATUS_LABELS[row.original.status],
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => renderLetterActions(row.original, handlers),
    },
  ]
}
