import { h } from 'vue'
import { History } from '@lucide/vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import type { ExamPackageSummary } from '../types'

export interface ReviewColumnOptions {
  subjectName: (id: string) => string
  gradeName: (id: string) => string
  onOpen: (pkg: ExamPackageSummary) => void
  onHistory?: (pkg: ExamPackageSummary) => void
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
      id: 'no',
      header: 'No',
      size: 48,
      enableSorting: false,
      meta: { align: 'center', mobile: 'hide', fixed: true },
      cell: ({ row }) => String(row.index + 1),
    },
    {
      id: 'title',
      header: 'Paket',
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'block min-w-56 whitespace-normal break-words normal-nums' },
          row.original.title,
        ),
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
      size: 112,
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
      size: 120,
      meta: {
        align: 'center',
        mobileLabel: 'Jumlah Soal',
        mobileValue: (row: ExamPackageSummary) => itemsLabel(row),
      },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, itemsLabel(row.original)),
    },
    {
      id: 'updated',
      header: 'Diajukan',
      size: 168,
      meta: {
        align: 'center',
        mobileLabel: 'Diajukan',
        mobileValue: (row: ExamPackageSummary) => updatedLabel(row),
      },
      cell: ({ row }) =>
        h('span', { class: 'normal-nums' }, updatedLabel(row.original)),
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
          items: options.onHistory
            ? [
                {
                  label: 'Riwayat',
                  icon: History,
                  onClick: () => options.onHistory?.(row.original),
                },
              ]
            : [],
          onView: () => options.onOpen(row.original),
        }),
    },
  ]
}
