import { h } from 'vue'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { CandidateStudent } from '@/features/exam-event/services/examEventService'

export type ParticipantNumberRow = CandidateStudent & { number: string | null }

export const participantNumberColumns: DataTableColumnDef<ParticipantNumberRow>[] =
  [
    {
      id: 'number',
      header: 'No. Peserta',
      meta: {
        align: 'center',
        mobileLabel: 'No. Peserta',
        mobileValue: (row: ParticipantNumberRow) =>
          row.number ?? 'Belum diterbitkan',
      },
      cell: ({ row }) =>
        row.original.number ??
        h(Badge, { variant: 'warning' }, () => 'Belum diterbitkan'),
    },
    {
      id: 'name',
      header: 'Nama',
      meta: { align: 'left', strong: true, mobileLabel: 'Nama' },
      cell: ({ row }) => row.original.name ?? '-',
    },
    {
      id: 'nis',
      header: 'NIS',
      meta: { align: 'left', mobileLabel: 'NIS' },
      cell: ({ row }) => row.original.nis ?? '-',
    },
    {
      id: 'grade',
      header: 'Tingkat',
      meta: { sortKind: 'grade', align: 'center', mobileLabel: 'Tingkat' },
      cell: ({ row }) => gradeText(row.original.gradeName),
    },
    {
      id: 'class',
      header: 'Kelas',
      meta: { sortKind: 'grade', align: 'center', mobileLabel: 'Kelas' },
      cell: ({ row }) => row.original.className ?? '-',
    },
  ]
