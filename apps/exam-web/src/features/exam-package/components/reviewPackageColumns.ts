import { h } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import type { ExamPackageSummary } from '../types'

export interface ReviewColumnOptions {
  subjectName: (id: string) => string
  gradeName: (id: string) => string
  onOpen: (pkg: ExamPackageSummary) => void
}

const itemsLabel = (pkg: ExamPackageSummary) => `${pkg.itemCount} soal`

const updatedLabel = (pkg: ExamPackageSummary) =>
  new Date(pkg.updatedAt).toLocaleString('id-ID', {
    dateStyle: 'medium',
    timeStyle: 'short',
  })

export function buildReviewColumns(
  options: ReviewColumnOptions,
): DataTableColumnDef<ExamPackageSummary>[] {
  return [
    {
      id: 'title',
      header: 'Paket',
      meta: { align: 'left', strong: true },
      cell: ({ row }) => row.original.title,
    },
    {
      id: 'subject',
      header: 'Mata Pelajaran',
      meta: {
        mobileLabel: 'Mata Pelajaran',
        mobileValue: (row: ExamPackageSummary) =>
          options.subjectName(row.subjectId),
      },
      cell: ({ row }) => options.subjectName(row.original.subjectId),
    },
    {
      id: 'grade',
      header: 'Tingkat',
      meta: {
        sortKind: 'grade',
        align: 'center',
        mobileLabel: 'Tingkat',
        mobileValue: (row: ExamPackageSummary) =>
          options.gradeName(row.gradeId),
      },
      cell: ({ row }) => options.gradeName(row.original.gradeId),
    },
    {
      id: 'items',
      header: 'Jumlah Soal',
      meta: {
        align: 'center',
        mobileLabel: 'Jumlah Soal',
        mobileValue: (row: ExamPackageSummary) => itemsLabel(row),
      },
      cell: ({ row }) => h('span', itemsLabel(row.original)),
    },
    {
      id: 'updated',
      header: 'Diajukan',
      meta: {
        mobileLabel: 'Diajukan',
        mobileValue: (row: ExamPackageSummary) => updatedLabel(row),
      },
      cell: ({ row }) => h('span', updatedLabel(row.original)),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      cell: ({ row }) =>
        h(ActionCell, {
          hideEdit: true,
          hideDelete: true,
          viewLabel: 'Tinjau',
          onView: () => options.onOpen(row.original),
        }),
    },
  ]
}
