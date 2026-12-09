import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { formatCounselingDate } from '@/shared/format'
import {
  CASE_CATEGORY_LABELS,
  CASE_STATUS_LABELS,
  CASE_STATUS_VARIANTS,
} from '@/shared/labels'
import type { TableColumn } from '@/shared/table'
import type { StudentProfileCase } from '../types'

export function createProfileCaseColumns(): TableColumn<StudentProfileCase>[] {
  return [
    {
      accessorKey: 'caseNumber',
      header: 'No. Kasus',
      meta: { mobileLabel: 'No. Kasus' },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.caseNumber),
    },
    {
      accessorKey: 'title',
      header: 'Judul Kasus',
      meta: { strong: true, mobile: 'title' },
    },
    {
      accessorKey: 'category',
      header: 'Bidang',
      meta: {
        mobileLabel: 'Bidang',
        mobileValue: (row) => CASE_CATEGORY_LABELS[row.category],
      },
      cell: ({ row }) => CASE_CATEGORY_LABELS[row.original.category],
    },
    {
      accessorKey: 'assignedCounselorName',
      header: 'Konselor',
      meta: {
        mobileLabel: 'Konselor',
        mobileValue: (row) => row.assignedCounselorName ?? '-',
      },
      cell: ({ row }) => row.original.assignedCounselorName ?? '-',
    },
    {
      accessorKey: 'openedOn',
      header: 'Tanggal Buka',
      meta: {
        mobileLabel: 'Tanggal Buka',
        mobileValue: (row) => formatCounselingDate(row.openedOn),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          formatCounselingDate(row.original.openedOn),
        ),
    },
    {
      accessorKey: 'sessionCount',
      header: 'Jumlah Sesi',
      meta: {
        align: 'right',
        mobileLabel: 'Jumlah Sesi',
        mobileValue: (row) => `${row.sessionCount} sesi`,
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          `${row.original.sessionCount} sesi`,
        ),
    },
    {
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row) => CASE_STATUS_LABELS[row.status],
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: CASE_STATUS_VARIANTS[row.original.status] },
          () => CASE_STATUS_LABELS[row.original.status],
        ),
    },
  ]
}
