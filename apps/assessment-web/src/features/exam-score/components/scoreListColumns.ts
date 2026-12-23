import { genderInitial } from '@mts241alikhlash/web-shared/constants/labels'
import { formatNumber } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Input } from '@mts241alikhlash/ui/input'
import ManualScoreMark from '@/shared/components/ManualScoreMark.vue'
import { sanitizeDecimalScoreInput } from '@/shared/utils/scoreInput'
import type { ExamScore } from '../types'

function isAdjusted(row: ExamScore): boolean {
  return row.adjustedScore !== null && row.adjustedScore !== undefined
}

function rawText(row: ExamScore): string {
  return `${row.rawScore} / ${row.maxScore}`
}

function scoreText(row: ExamScore): string {
  return formatNumber(row.score)
}

function shownText(row: ExamScore): string {
  return isAdjusted(row)
    ? `${formatNumber(row.adjustedScore ?? 0)} (diubah)`
    : scoreText(row)
}

function statusText(row: ExamScore): string {
  if (isAdjusted(row)) return 'Nilai diubah'
  return row.absent ? 'Belum ada nilai' : 'Terkirim'
}

export interface ScoreEdit {
  value: (row: ExamScore) => string
  set: (row: ExamScore, value: string) => void
}

export interface ScoreColumnOptions {
  nisn?: (row: ExamScore) => string
  edit?: ScoreEdit | null
}

export function buildScoreColumns(
  options: ScoreColumnOptions = {},
): DataTableColumnDef<ExamScore>[] {
  return [
    {
      id: 'no',
      header: 'No',
      size: 56,
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => row.index + 1,
    },
    {
      id: 'name',
      header: 'Nama Siswa',
      accessorFn: (row) => row.studentName ?? '',
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) => row.original.studentName ?? '-',
    },
    {
      id: 'nis',
      header: 'NIS',
      accessorFn: (row) => row.studentNis ?? '',
      meta: {
        align: 'center',
        mobileLabel: 'NIS',
        mobileValue: (row: ExamScore) => row.studentNis ?? '-',
      },
      cell: ({ row }) => row.original.studentNis ?? '-',
    },
    {
      id: 'nisn',
      header: 'NISN',
      accessorFn: (row) => options.nisn?.(row) ?? '',
      meta: {
        align: 'center',
        mobileLabel: 'NISN',
        mobileValue: (row: ExamScore) => options.nisn?.(row) ?? '-',
      },
      cell: ({ row }) => options.nisn?.(row.original) ?? '-',
    },
    {
      id: 'gender',
      header: 'L/P',
      size: 56,
      accessorFn: (row) => genderInitial(row.studentGender),
      meta: {
        align: 'center',
        mobileLabel: 'L/P',
        mobileValue: (row: ExamScore) => genderInitial(row.studentGender),
      },
      cell: ({ row }) => genderInitial(row.original.studentGender),
    },
    {
      id: 'raw',
      header: 'Poin',
      accessorFn: (row) => row.rawScore,
      meta: { align: 'center', mobileLabel: 'Poin', mobileValue: rawText },
      cell: ({ row }) => rawText(row.original),
    },
    {
      id: 'score',
      header: 'Nilai',
      accessorFn: (row) => row.adjustedScore ?? row.score,
      meta: { align: 'center', mobileLabel: 'Nilai', mobileValue: shownText },
      cell: ({ row }) => {
        const score = row.original
        const edit = options.edit
        if (edit) {
          return h(Input, {
            modelValue: edit.value(score),
            inputmode: 'numeric',
            maxlength: 5,
            class: 'mx-auto w-20 text-center',
            placeholder: scoreText(score),
            'aria-label': `Nilai ubah ${score.studentName ?? ''}`,
            'onUpdate:modelValue': (value: string | number) =>
              edit.set(score, sanitizeDecimalScoreInput(String(value))),
          })
        }
        if (!isAdjusted(score)) return scoreText(score)
        return h(ManualScoreMark, {
          score: formatNumber(score.adjustedScore ?? 0),
          original: score.absent ? '-' : scoreText(score),
        })
      },
    },
    {
      id: 'status',
      header: 'Keterangan',
      accessorFn: statusText,
      meta: {
        align: 'center',
        mobileLabel: 'Keterangan',
        mobileValue: statusText,
      },
      cell: ({ row }) => statusText(row.original),
    },
  ]
}
