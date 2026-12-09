import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { formatCounselingDate } from '@/shared/format'
import {
  LETTER_STATUS_LABELS,
  LETTER_STATUS_VARIANTS,
  LETTER_TYPE_LABELS,
} from '@/shared/labels'
import type { TableColumn } from '@/shared/table'
import type { StudentProfileLetter } from '../types'

export function createProfileLetterColumns(): TableColumn<StudentProfileLetter>[] {
  return [
    {
      accessorKey: 'letterNumber',
      header: 'Nomor Surat',
      meta: {
        mobileLabel: 'Nomor Surat',
        mobileValue: (row) => row.letterNumber ?? 'Draf',
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          row.original.letterNumber ?? 'Draf',
        ),
    },
    {
      accessorKey: 'letterType',
      header: 'Jenis',
      meta: {
        mobileLabel: 'Jenis',
        mobileValue: (row) => LETTER_TYPE_LABELS[row.letterType],
      },
      cell: ({ row }) => LETTER_TYPE_LABELS[row.original.letterType],
    },
    {
      accessorKey: 'subject',
      header: 'Perihal',
      meta: { strong: true, mobile: 'title' },
    },
    {
      accessorKey: 'letterDate',
      header: 'Tanggal',
      meta: {
        mobileLabel: 'Tanggal',
        mobileValue: (row) => formatCounselingDate(row.letterDate),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          formatCounselingDate(row.original.letterDate),
        ),
    },
    {
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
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
  ]
}
