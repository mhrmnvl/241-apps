import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Printer } from '@lucide/vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import type { GradingSchedule } from '@/features/exam-grading/types'
import { gradeOfClassroom } from '@/features/exam-shared/classroomName'

export interface RecapSubjectNode {
  id: string
  subject: string
  classes: GradingSchedule[]
}

const printItem = (onClick: () => void) => ({
  label: 'Cetak',
  icon: Printer,
  onClick,
})

export function buildRecapSubjectColumns(options: {
  onOpen: (node: RecapSubjectNode) => void
  onPrint: (node: RecapSubjectNode) => void
}): DataTableColumnDef<RecapSubjectNode>[] {
  return [
    {
      id: 'subject',
      header: 'Mata Pelajaran',
      meta: {
        strong: true,
        mobile: 'title',
        mobileValue: (row: RecapSubjectNode) => row.subject,
      },
      cell: ({ row }) => row.original.subject,
    },
    {
      id: 'classes',
      header: 'Jumlah Kelas',
      meta: {
        align: 'center',
        mobileValue: (row: RecapSubjectNode) => row.classes.length,
      },
      cell: ({ row }) => String(row.original.classes.length),
    },
    {
      id: 'sessions',
      header: 'Jumlah Siswa',
      meta: {
        align: 'center',
        mobileValue: (row: RecapSubjectNode) =>
          row.classes.reduce((sum, item) => sum + item.sessions, 0),
      },
      cell: ({ row }) =>
        String(
          row.original.classes.reduce((sum, item) => sum + item.sessions, 0),
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          manageLabel: 'Lihat',
          hideEdit: true,
          hideDelete: true,
          items: [printItem(() => options.onPrint(row.original))],
          onManage: () => options.onOpen(row.original),
        }),
    },
  ]
}

export function buildRecapClassColumns(options: {
  onOpen: (schedule: GradingSchedule) => void
  onScorePreview: (schedule: GradingSchedule) => void
  onPrint: (schedule: GradingSchedule) => void
}): DataTableColumnDef<GradingSchedule>[] {
  return [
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
        strong: true,
        mobile: 'title',
        mobileValue: (row: GradingSchedule) => row.classroomName ?? '-',
      },
      cell: ({ row }) => row.original.classroomName ?? '-',
    },
    {
      id: 'date',
      header: 'Hari, Tanggal',
      meta: {
        align: 'center',
        mobileLabel: 'Hari, Tanggal',
        mobileValue: (row: GradingSchedule) =>
          formatDate(row.startsAt, 'weekdayLong'),
        sortValue: (row: GradingSchedule) => row.startsAt,
      },
      cell: ({ row }) => formatDate(row.original.startsAt, 'weekdayLong'),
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
        mobileValue: (row: GradingSchedule) => row.sessions,
      },
      cell: ({ row }) => String(row.original.sessions),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          manageLabel: 'Lihat',
          hideEdit: true,
          hideDelete: true,
          items: [
            {
              label: 'Pratinjau Nilai',
              onClick: () => options.onScorePreview(row.original),
            },
            printItem(() => options.onPrint(row.original)),
          ],
          onManage: () => options.onOpen(row.original),
        }),
    },
  ]
}
