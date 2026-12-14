import { h } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Input } from '@mts241alikhlash/ui/input'
import ManualScoreMark from '@/shared/components/ManualScoreMark.vue'
import type { FinalScoreStudentDto, FinalScoreStudentRow } from '../types'

const fmt = (value: number | null | undefined) =>
  value === null || value === undefined
    ? '-'
    : new Intl.NumberFormat('id-ID', { maximumFractionDigits: 2 }).format(value)

const center = (
  id: string,
  header: string,
  read: (row: FinalScoreStudentRow) => string,
): DataTableColumnDef<FinalScoreStudentRow> => ({
  id,
  header,
  meta: { align: 'center', mobileLabel: header, mobileValue: read },
  cell: ({ row }) => read(row.original),
})

const PART_COLUMNS = [
  ['sumatif', 'Rerata Sumatif'],
  ['sas', 'ASAS'],
] as const

export interface FinalScoreColumnOptions {
  rows: FinalScoreStudentRow[]
  editing: boolean
  draft: Record<string, string>
  onUpdateDraft: (enrollmentId: string, raw: string) => void
  onOpenStudent: (student: FinalScoreStudentDto) => void
}

export function buildFinalScoreColumns(
  options: FinalScoreColumnOptions,
): DataTableColumnDef<FinalScoreStudentRow>[] {
  const typeColumns = PART_COLUMNS.filter(([key]) =>
    options.rows.some((row) => row[key] !== null && row[key] !== undefined),
  ).map(([key, header]) => center(key, header, (row) => fmt(row[key])))

  return [
    {
      id: 'no',
      header: 'No',
      size: 48,
      meta: { align: 'center', mobile: 'hide' },
      cell: ({ row }) => row.original.no,
    },
    {
      id: 'name',
      header: 'Nama',
      size: 220,
      meta: { align: 'left', strong: true, mobile: 'title', sortable: true },
      accessorFn: (row) => row.studentName ?? '',
      cell: ({ row }) => row.original.studentName ?? '-',
    },
    center('nis', 'NIS', (row) => row.studentNis ?? '-'),
    center('nisn', 'NISN', (row) => row.studentNisn ?? '-'),
    ...typeColumns,
    {
      id: 'score',
      header: 'Nilai Akhir',
      size: 128,
      meta: {
        align: 'center',
        mobileLabel: 'Nilai Akhir',
        mobileValue: (row: FinalScoreStudentRow) =>
          row.manualScore === null || row.manualScore === undefined
            ? fmt(row.score)
            : `${fmt(row.score)} (diubah)`,
      },
      cell: ({ row }) => {
        const student = row.original
        if (options.editing) {
          return h(Input, {
            modelValue: options.draft[student.enrollmentId] ?? '',
            inputmode: 'numeric',
            maxlength: 5,
            class: 'mx-auto w-20 text-center',
            placeholder: fmt(student.calculatedScore ?? student.score),
            'aria-label': `Nilai ubah ${student.studentName ?? ''}`,
            'data-row-click-ignore': '',
            'onUpdate:modelValue': (v: string | number) => {
              options.onUpdateDraft(student.enrollmentId, String(v))
            },
          })
        }
        if (student.manualScore === null || student.manualScore === undefined) {
          return fmt(student.score)
        }
        return h(ManualScoreMark, {
          score: fmt(student.score),
          original: fmt(student.calculatedScore ?? null),
        })
      },
    },
    {
      ...center('predicate', 'Predikat', (row) => row.predicate ?? '-'),
      size: 88,
    },
    {
      id: 'complete',
      header: 'Ketuntasan',
      size: 104,
      meta: {
        align: 'center',
        mobileLabel: 'Ketuntasan',
        mobileValue: (row: FinalScoreStudentRow) =>
          row.isComplete === null || row.isComplete === undefined
            ? '-'
            : row.isComplete
              ? 'Tuntas'
              : 'Belum',
      },
      cell: ({ row }) =>
        row.original.isComplete === null ||
        row.original.isComplete === undefined
          ? '-'
          : h(
              Badge,
              {
                variant: row.original.isComplete ? 'success' : 'destructive',
              },
              () => (row.original.isComplete ? 'Tuntas' : 'Belum'),
            ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      size: 56,
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          viewLabel: 'Rincian',
          hideEdit: true,
          hideDelete: true,
          onView: () => options.onOpenStudent(row.original),
        }),
    },
  ]
}
