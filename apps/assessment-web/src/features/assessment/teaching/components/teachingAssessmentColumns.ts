import { formatNumber } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import type { FinalScoreStudentDto } from '@/features/assessment/final-score'

export interface StudentOverviewRow extends FinalScoreStudentDto {
  id: string
  no: number
}

export function createTeachingAssessmentColumns(): DataTableColumnDef<StudentOverviewRow>[] {
  return [
    {
      id: 'no',
      header: 'No',
      size: 48,
      enableSorting: false,
      meta: { align: 'center', mobile: 'hide', fixed: true },
      cell: ({ row }) => String(row.original.no),
    },
    {
      id: 'studentName',
      header: 'Nama Siswa',
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) => row.original.studentName ?? '-',
    },
    {
      id: 'studentNis',
      header: 'NIS',
      size: 112,
      meta: { align: 'center', mobileLabel: 'NIS' },
      cell: ({ row }) => row.original.studentNis ?? '-',
    },
    {
      id: 'summative',
      header: 'Sumatif',
      size: 96,
      meta: { align: 'center', mobileLabel: 'Sumatif' },
      cell: ({ row }) => formatNumber(row.original.summative),
    },
    {
      id: 'sas',
      header: 'ASAS',
      size: 96,
      meta: { align: 'center', mobileLabel: 'ASAS' },
      cell: ({ row }) => formatNumber(row.original.sas),
    },
    {
      id: 'finalScore',
      header: 'Nilai Akhir',
      size: 104,
      meta: { align: 'center', mobileLabel: 'Nilai Akhir' },
      cell: ({ row }) =>
        formatNumber(row.original.score ?? row.original.calculatedScore),
    },
    {
      id: 'predicate',
      header: 'Predikat',
      size: 88,
      meta: { align: 'center', mobileLabel: 'Predikat' },
      cell: ({ row }) => row.original.predicate ?? '-',
    },
    {
      id: 'competency',
      header: 'Capaian Kompetensi',
      meta: { align: 'left', mobileLabel: 'Capaian Kompetensi' },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'block min-w-56 whitespace-normal normal-nums' },
          row.original.competency?.trim() || '-',
        ),
    },
  ]
}
