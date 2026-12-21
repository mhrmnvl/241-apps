import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import type { FinalScoreStudentDto } from '@/features/assessment/final-score'

export interface StudentOverviewRow extends FinalScoreStudentDto {
  id: string
  no: number
}

function fmt(value: number | null | undefined): string {
  if (value === null || value === undefined) return '-'
  return new Intl.NumberFormat('id-ID', { maximumFractionDigits: 2 }).format(
    value,
  )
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
      id: 'sumatif',
      header: 'Sumatif',
      size: 96,
      meta: { align: 'center', mobileLabel: 'Sumatif' },
      cell: ({ row }) => fmt(row.original.sumatif),
    },
    {
      id: 'sas',
      header: 'ASAS',
      size: 96,
      meta: { align: 'center', mobileLabel: 'ASAS' },
      cell: ({ row }) => fmt(row.original.sas),
    },
    {
      id: 'finalScore',
      header: 'Nilai Akhir',
      size: 104,
      meta: { align: 'center', mobileLabel: 'Nilai Akhir' },
      cell: ({ row }) =>
        fmt(row.original.score ?? row.original.calculatedScore),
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
