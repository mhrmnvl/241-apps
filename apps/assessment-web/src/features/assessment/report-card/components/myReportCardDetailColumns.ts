import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { ReportCardSubjectDto } from '../types'

function formatScore(value: number): string {
  return Number(value).toFixed(2)
}

export const myReportCardDetailColumns: DataTableColumnDef<ReportCardSubjectDto>[] =
  [
    {
      id: 'no',
      header: 'No',
      size: 48,
      enableSorting: false,
      meta: { align: 'center', mobile: 'hide', fixed: true },
      cell: ({ row }) => String(row.index + 1),
    },
    {
      accessorKey: 'subjectName',
      header: 'Mata Pelajaran',
      meta: { align: 'left', strong: true, mobile: 'title' },
    },
    {
      accessorKey: 'passingScore',
      header: 'KKTP',
      size: 88,
      meta: { align: 'center', mobileLabel: 'KKTP' },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, String(row.original.passingScore)),
    },
    {
      accessorKey: 'score',
      header: 'Nilai',
      size: 96,
      meta: {
        align: 'center',
        mobileLabel: 'Nilai',
        mobileValue: (row: ReportCardSubjectDto) => formatScore(row.score),
      },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, formatScore(row.original.score)),
    },
    {
      accessorKey: 'predicate',
      header: 'Predikat',
      size: 96,
      meta: { align: 'center', mobileLabel: 'Predikat' },
    },
    {
      accessorKey: 'isComplete',
      header: 'Status',
      size: 120,
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: ReportCardSubjectDto) =>
          row.isComplete ? 'Tuntas' : 'Belum Tuntas',
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isComplete ? 'success' : 'destructive' },
          () => (row.original.isComplete ? 'Tuntas' : 'Belum Tuntas'),
        ),
    },
  ]
