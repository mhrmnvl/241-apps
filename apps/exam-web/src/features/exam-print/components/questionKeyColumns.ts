import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Printer } from '@lucide/vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import type { QuestionKeyTarget } from '../services/questionKeySheetService'

export interface QuestionKeySubjectGroup {
  id: string
  subject: string
  grades: QuestionKeyTarget[]
}

const printItem = (onClick: () => void) => ({
  label: 'Cetak',
  icon: Printer,
  onClick,
})

export function buildQuestionKeySubjectColumns(options: {
  onOpen: (group: QuestionKeySubjectGroup) => void
  onPrint: (group: QuestionKeySubjectGroup) => void
}): DataTableColumnDef<QuestionKeySubjectGroup>[] {
  return [
    {
      id: 'subject',
      header: 'Mata Pelajaran',
      meta: {
        strong: true,
        mobile: 'title',
        mobileValue: (row: QuestionKeySubjectGroup) => row.subject,
      },
      cell: ({ row }) => row.original.subject,
    },
    {
      id: 'grades',
      header: 'Jumlah Tingkat',
      meta: {
        align: 'center',
        mobileValue: (row: QuestionKeySubjectGroup) => row.grades.length,
      },
      cell: ({ row }) => String(row.original.grades.length),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          manageLabel: 'Lihat',
          hideEdit: true,
          hideDelete: true,
          items: [printItem(() => options.onPrint(row.original))],
          onManage: () => options.onOpen(row.original),
        }),
    },
  ]
}

export function buildQuestionKeyGradeColumns(options: {
  onPreview: (target: QuestionKeyTarget) => void
  onPrint: (target: QuestionKeyTarget) => void
}): DataTableColumnDef<QuestionKeyTarget>[] {
  return [
    {
      id: 'grade',
      header: 'Tingkat',
      meta: {
        sortKind: 'grade',
        strong: true,
        mobile: 'title',
        mobileValue: (row: QuestionKeyTarget) => gradeText(row.gradeName),
      },
      cell: ({ row }) => gradeText(row.original.gradeName),
    },
    {
      id: 'date',
      header: 'Hari, Tanggal',
      meta: {
        align: 'center',
        mobileLabel: 'Hari, Tanggal',
        mobileValue: (row: QuestionKeyTarget) =>
          formatDate(row.startsAt, 'weekdayLong'),
        sortValue: (row: QuestionKeyTarget) => row.startsAt,
      },
      cell: ({ row }) => formatDate(row.original.startsAt, 'weekdayLong'),
    },
    {
      id: 'start',
      header: 'Jam Mulai',
      meta: {
        align: 'center',
        mobileLabel: 'Jam Mulai',
        mobileValue: (row: QuestionKeyTarget) => formatTime(row.startsAt),
        sortValue: (row: QuestionKeyTarget) => row.startsAt,
      },
      cell: ({ row }) => formatTime(row.original.startsAt),
    },
    {
      id: 'end',
      header: 'Jam Selesai',
      meta: {
        align: 'center',
        mobileLabel: 'Jam Selesai',
        mobileValue: (row: QuestionKeyTarget) => formatTime(row.endsAt),
        sortValue: (row: QuestionKeyTarget) => row.endsAt,
      },
      cell: ({ row }) => formatTime(row.original.endsAt),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          manageLabel: 'Pratinjau',
          hideEdit: true,
          hideDelete: true,
          items: [printItem(() => options.onPrint(row.original))],
          onManage: () => options.onPreview(row.original),
        }),
    },
  ]
}
