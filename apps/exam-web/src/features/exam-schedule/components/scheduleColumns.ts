import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { h } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { gradeOfClassroom } from '@/features/exam-shared/classroomName'
import type { ExamSchedule } from '../types'
import { examTypeLabel, phaseLabel, phaseTone } from '../types'
import { schedulePhase } from '../utils/schedulePhase'
import {
  scheduleActions,
  scheduleHasActions,
  type ScheduleColumnOptions,
} from './scheduleColumnActions'

export { scheduleActions, scheduleHasActions, type ScheduleColumnOptions }

const BADGE_VARIANT = {
  neutral: 'outline',
  info: 'info',
  success: 'success',
  warning: 'warning',
} as const

const typeText = (schedule: ExamSchedule) =>
  schedule.kind === 'MAKEUP'
    ? `${examTypeLabel(schedule.type)} · Susulan`
    : examTypeLabel(schedule.type)
const classroomText = (schedule: ExamSchedule) => schedule.classroomName ?? '-'
const durationText = (schedule: ExamSchedule) =>
  `${schedule.durationMinutes} menit`

export function buildScheduleColumns(
  options: ScheduleColumnOptions,
): DataTableColumnDef<ExamSchedule>[] {
  const subjectOf = (schedule: ExamSchedule) =>
    options.subjectName?.(schedule) ?? schedule.packageTitle ?? '-'

  const phase = (schedule: ExamSchedule) =>
    schedulePhase(schedule, options.now())

  return [
    {
      id: 'type',
      header: 'Jenis',
      meta: {
        align: 'center',
        mobileLabel: 'Jenis',
        mobileValue: typeText,
      },
      cell: ({ row }) => typeText(row.original),
    },
    {
      id: 'package',
      header: 'Mata Pelajaran',
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) =>
        row.original.kind === 'MAKEUP'
          ? h('span', { class: 'flex items-center gap-2' }, [
              subjectOf(row.original),
              h(Badge, { variant: 'outline' }, () => 'Susulan'),
            ])
          : subjectOf(row.original),
    },
    {
      id: 'grade',
      header: 'Tingkat',
      meta: {
        sortKind: 'grade',
        align: 'center',
        mobileLabel: 'Tingkat',
        mobileValue: (row: ExamSchedule) =>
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
        mobileValue: (row: ExamSchedule) => formatDate(row.startsAt),
        sortValue: (row: ExamSchedule) => row.startsAt,
      },
      cell: ({ row }) => formatDate(row.original.startsAt),
    },
    {
      id: 'start',
      header: 'Jam Mulai',
      meta: {
        align: 'center',
        mobileLabel: 'Jam Mulai',
        mobileValue: (row: ExamSchedule) => formatTime(row.startsAt),
        sortValue: (row: ExamSchedule) => row.startsAt,
      },
      cell: ({ row }) => formatTime(row.original.startsAt),
    },
    {
      id: 'end',
      header: 'Jam Selesai',
      meta: {
        align: 'center',
        mobileLabel: 'Jam Selesai',
        mobileValue: (row: ExamSchedule) => formatTime(row.endsAt),
        sortValue: (row: ExamSchedule) => row.endsAt,
      },
      cell: ({ row }) => formatTime(row.original.endsAt),
    },
    {
      id: 'duration',
      header: 'Durasi',
      meta: {
        align: 'center',
        mobileLabel: 'Durasi',
        mobileValue: durationText,
      },
      cell: ({ row }) => durationText(row.original),
    },
    {
      id: 'phase',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: ExamSchedule) => phaseLabel(phase(row)),
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: BADGE_VARIANT[phaseTone(phase(row.original))] },
          () => phaseLabel(phase(row.original)),
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      cell: ({ row }) => {
        const { canEdit, items } = scheduleActions(
          row.original,
          options,
          options.now(),
        )
        if (!canEdit && items.length === 0) return null
        return h(ActionCell, {
          editLabel: 'Ubah',
          hideEdit: !canEdit,
          hideDelete: true,
          items,
          onEdit: () => options.onEdit(row.original),
        })
      },
    },
  ]
}
