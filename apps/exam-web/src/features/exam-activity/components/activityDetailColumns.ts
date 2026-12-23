import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import {
  classOfClassroom,
  gradeOfClassroom,
} from '@/features/exam-shared/classroomName'
import type { ExamActivityDetail } from '../types'

export type ActivityScheduleRow = ExamActivityDetail['schedules'][number]

export const activityScheduleColumns: DataTableColumnDef<ActivityScheduleRow>[] =
  [
    {
      id: 'grade',
      header: 'Tingkat',
      meta: {
        sortKind: 'grade',
        align: 'center',
        mobileLabel: 'Tingkat',
        mobileValue: (row: ActivityScheduleRow) =>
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
        mobile: 'title',
        mobileValue: (row: ActivityScheduleRow) =>
          classOfClassroom(row.classroomName ?? null),
      },
      cell: ({ row }) => classOfClassroom(row.original.classroomName ?? null),
    },
    {
      id: 'date',
      header: 'Tanggal',
      meta: {
        align: 'center',
        mobileLabel: 'Tanggal',
        mobileValue: (row: ActivityScheduleRow) => formatDate(row.startsAt),
        sortValue: (row: ActivityScheduleRow) => row.startsAt,
      },
      cell: ({ row }) => formatDate(row.original.startsAt),
    },
    {
      id: 'start',
      header: 'Jam Mulai',
      meta: {
        align: 'center',
        mobileLabel: 'Jam Mulai',
        mobileValue: (row: ActivityScheduleRow) => formatTime(row.startsAt),
        sortValue: (row: ActivityScheduleRow) => row.startsAt,
      },
      cell: ({ row }) => formatTime(row.original.startsAt),
    },
    {
      id: 'end',
      header: 'Jam Selesai',
      meta: {
        align: 'center',
        mobileLabel: 'Jam Selesai',
        mobileValue: (row: ActivityScheduleRow) => formatTime(row.endsAt),
        sortValue: (row: ActivityScheduleRow) => row.endsAt,
      },
      cell: ({ row }) => formatTime(row.original.endsAt),
    },
  ]
