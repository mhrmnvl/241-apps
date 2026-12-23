import { formatNumber } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { sessionStatusLabel } from '@/features/exam-schedule/types'
import type { GradingSessionRow } from '../types'
import { publicationLabel } from '../types'

const makeupText = (row: GradingSessionRow) => (row.makeup ? 'Susulan' : '-')
const statusText = (row: GradingSessionRow) =>
  row.status == null
    ? row.makeup
      ? 'Belum ikut susulan'
      : 'Belum mengerjakan'
    : sessionStatusLabel(row.status)
const studentText = (row: GradingSessionRow) =>
  row.studentName ?? 'Siswa tidak ditemukan'
const numberText = (row: GradingSessionRow) => row.participantNumber ?? '-'
const scoreText = (row: GradingSessionRow) =>
  row.sessionId == null
    ? '0'
    : row.rawScore == null || row.maxScore == null
      ? '-'
      : `${formatNumber(row.rawScore)} / ${formatNumber(row.maxScore)}`

export function buildGradingSessionColumns(options: {
  onOpen: (session: GradingSessionRow) => void
}): DataTableColumnDef<GradingSessionRow>[] {
  return [
    {
      id: 'participantNumber',
      header: 'No. Peserta',
      meta: {
        align: 'center',
        strong: true,
        mobileLabel: 'No. Peserta',
        mobileValue: numberText,
      },
      cell: ({ row }) => numberText(row.original),
    },
    {
      id: 'student',
      header: 'Nama Siswa',
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) => studentText(row.original),
    },
    {
      id: 'makeup',
      header: 'Susulan',
      meta: {
        align: 'center',
        mobileLabel: 'Susulan',
        mobileValue: makeupText,
      },
      cell: ({ row }) => makeupText(row.original),
    },
    {
      id: 'score',
      header: 'Nilai',
      meta: { align: 'center', mobileLabel: 'Nilai', mobileValue: scoreText },
      cell: ({ row }) => scoreText(row.original),
    },
    {
      id: 'publication',
      header: 'Nilai ke penilaian',
      meta: {
        align: 'center',
        mobileLabel: 'Nilai ke penilaian',
        mobileValue: (row: GradingSessionRow) =>
          publicationLabel(row.publication),
      },
      cell: ({ row }) => publicationLabel(row.original.publication),
    },
    {
      id: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: statusText,
      },
      cell: ({ row }) =>
        h(
          Badge,
          {
            variant: row.original.awaitingGrading
              ? 'destructive'
              : row.original.sessionId == null
                ? 'secondary'
                : 'outline',
          },
          () => statusText(row.original),
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        row.original.sessionId == null
          ? '-'
          : h(ActionCell, {
              viewLabel: row.original.awaitingGrading ? 'Nilai' : 'Lihat',
              hideEdit: true,
              hideDelete: true,
              onView: () => options.onOpen(row.original),
            }),
    },
  ]
}
