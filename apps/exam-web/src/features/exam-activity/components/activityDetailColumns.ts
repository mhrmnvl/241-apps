import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import {
  classOfClassroom,
  gradeOfClassroom,
} from '@/features/exam-shared/classroomName'
import type { ExamActivityDetail } from '../types'

export type ActivityScheduleRow = ExamActivityDetail['schedules'][number]

export const formatActivityDate = (iso: string): string =>
  new Intl.DateTimeFormat('id-ID', {
    timeZone: 'Asia/Jakarta',
    dateStyle: 'long',
  }).format(new Date(iso))

export const formatActivityClock = (iso: string): string =>
  new Intl.DateTimeFormat('id-ID', {
    timeZone: 'Asia/Jakarta',
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
  }).format(new Date(iso))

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
        mobileValue: (row: ActivityScheduleRow) =>
          formatActivityDate(row.startsAt),
        sortValue: (row: ActivityScheduleRow) => row.startsAt,
      },
      cell: ({ row }) => formatActivityDate(row.original.startsAt),
    },
    {
      id: 'start',
      header: 'Jam Mulai',
      meta: {
        align: 'center',
        mobileLabel: 'Jam Mulai',
        mobileValue: (row: ActivityScheduleRow) =>
          formatActivityClock(row.startsAt),
        sortValue: (row: ActivityScheduleRow) => row.startsAt,
      },
      cell: ({ row }) => formatActivityClock(row.original.startsAt),
    },
    {
      id: 'end',
      header: 'Jam Selesai',
      meta: {
        align: 'center',
        mobileLabel: 'Jam Selesai',
        mobileValue: (row: ActivityScheduleRow) =>
          formatActivityClock(row.endsAt),
        sortValue: (row: ActivityScheduleRow) => row.endsAt,
      },
      cell: ({ row }) => formatActivityClock(row.original.endsAt),
    },
  ]
