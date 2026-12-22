import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { KeyRound, Users } from '@lucide/vue'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { gradeOfClassroom } from '@/features/exam-shared/classroomName'
import { examTypeLabel } from '@/features/exam-schedule/types'
import type { GradingSchedule } from '../types'

const typeText = (row: GradingSchedule) =>
  row.kind === 'MAKEUP'
    ? `${examTypeLabel(row.type)} · Susulan`
    : examTypeLabel(row.type)
const classroomText = (row: GradingSchedule) => row.classroomName ?? '-'

export function buildGradingScheduleColumns(options: {
  subjectName?: (schedule: GradingSchedule) => string
  onOpen: (schedule: GradingSchedule) => void
  canParticipants?: boolean
  onParticipants?: (schedule: GradingSchedule) => void
  canAdjustKey?: boolean
  onAdjustKey?: (schedule: GradingSchedule) => void
}): DataTableColumnDef<GradingSchedule>[] {
  return [
    {
      id: 'type',
      header: 'Jenis',
      meta: { align: 'center', mobileLabel: 'Jenis', mobileValue: typeText },
      cell: ({ row }) => typeText(row.original),
    },
    {
      id: 'title',
      header: 'Mata Pelajaran',
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) =>
        options.subjectName?.(row.original) ?? row.original.title,
    },
    {
      id: 'grade',
      header: 'Tingkat',
      meta: {
        sortKind: 'grade',
        align: 'center',
        mobileLabel: 'Tingkat',
        mobileValue: (row: GradingSchedule) =>
          gradeText(gradeOfClassroom(row.classroomName ?? null)),
      },
      cell: ({ row }) =>
        gradeText(gradeOfClassroom(row.original.classroomName ?? null)),
    },
    {
      id: 'classroom',
      header: 'Kelas',
      meta: {
        sortKind: 'grade',
        align: 'center',
        mobileLabel: 'Kelas',
        mobileValue: classroomText,
      },
      cell: ({ row }) => classroomText(row.original),
    },
    {
      id: 'date',
      header: 'Tanggal',
      meta: {
        align: 'center',
        mobileLabel: 'Tanggal',
        mobileValue: (row: GradingSchedule) => formatDate(row.startsAt),
        sortValue: (row: GradingSchedule) => row.startsAt,
      },
      cell: ({ row }) => formatDate(row.original.startsAt),
    },
    {
      id: 'start',
      header: 'Jam Mulai',
      meta: {
        align: 'center',
        mobileLabel: 'Jam Mulai',
        mobileValue: (row: GradingSchedule) => formatTime(row.startsAt),
        sortValue: (row: GradingSchedule) => row.startsAt,
      },
      cell: ({ row }) => formatTime(row.original.startsAt),
    },
    {
      id: 'end',
      header: 'Jam Selesai',
      meta: {
        align: 'center',
        mobileLabel: 'Jam Selesai',
        mobileValue: (row: GradingSchedule) => formatTime(row.endsAt),
        sortValue: (row: GradingSchedule) => row.endsAt,
      },
      cell: ({ row }) => formatTime(row.original.endsAt),
    },
    {
      id: 'sessions',
      header: 'Jumlah Siswa',
      meta: {
        align: 'center',
        mobileLabel: 'Jumlah Siswa',
        mobileValue: (row: GradingSchedule) => String(row.sessions),
      },
      cell: ({ row }) => String(row.original.sessions),
    },
    {
      id: 'awaiting',
      header: 'Perlu Dinilai',
      meta: {
        align: 'center',
        mobileLabel: 'Perlu Dinilai',
        mobileValue: (row: GradingSchedule) => String(row.awaitingGrading),
      },
      cell: ({ row }) =>
        h(
          Badge,
          {
            variant:
              row.original.awaitingGrading > 0 ? 'destructive' : 'outline',
          },
          () => String(row.original.awaitingGrading),
        ),
    },
    {
      id: 'graded',
      header: 'Selesai',
      meta: {
        align: 'center',
        mobileLabel: 'Selesai',
        mobileValue: (row: GradingSchedule) => String(row.graded),
      },
      cell: ({ row }) => String(row.original.graded),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        const items = []
        if (options.canParticipants && row.original.kind === 'MAKEUP') {
          items.push({
            label: 'Peserta',
            icon: Users,
            onClick: () => options.onParticipants?.(row.original),
          })
        }
        if (options.canAdjustKey && row.original.packageId) {
          items.push({
            label: 'Ralat kunci',
            icon: KeyRound,
            onClick: () => options.onAdjustKey?.(row.original),
          })
        }
        return h(ActionCell, {
          viewLabel: 'Buka',
          hideEdit: true,
          hideDelete: true,
          items,
          onView: () => options.onOpen(row.original),
        })
      },
    },
  ]
}
