import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Printer } from '@lucide/vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import type { ExamEvent } from '@/features/exam-event/types'
import { examTypeLabel } from '@/features/exam-schedule/types'
import type { PrintSchedule } from '../types'

export interface ScheduleDayEntry {
  id: string
  startsAt: string
  endsAt: string
  schedules: PrintSchedule[]
  subjectCount: number
  classCount: number
}

export function buildScheduleEventColumns(options: {
  onOpen: (event: ExamEvent) => void
  onPrint: (event: ExamEvent) => void
}): DataTableColumnDef<ExamEvent>[] {
  return [
    {
      id: 'type',
      header: 'Jenis',
      meta: {
        align: 'center',
        mobileValue: (row: ExamEvent) => examTypeLabel(row.type),
      },
      cell: ({ row }) => examTypeLabel(row.original.type),
    },
    {
      id: 'name',
      header: 'Periode Ujian',
      meta: { mobile: 'title', mobileValue: (row: ExamEvent) => row.name },
      cell: ({ row }) => row.original.name,
    },
    {
      id: 'startDate',
      header: 'Tanggal Mulai',
      meta: {
        align: 'center',
        mobileLabel: 'Tanggal Mulai',
        mobileValue: (row: ExamEvent) => formatDate(row.startsAt),
        sortValue: (row: ExamEvent) => row.startsAt,
      },
      cell: ({ row }) => formatDate(row.original.startsAt),
    },
    {
      id: 'endDate',
      header: 'Tanggal Selesai',
      meta: {
        align: 'center',
        mobileLabel: 'Tanggal Selesai',
        mobileValue: (row: ExamEvent) => formatDate(row.endsAt),
        sortValue: (row: ExamEvent) => row.endsAt,
      },
      cell: ({ row }) => formatDate(row.original.endsAt),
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
              label: 'Cetak',
              icon: Printer,
              onClick: () => options.onPrint(row.original),
            },
          ],
          onManage: () => options.onOpen(row.original),
        }),
    },
  ]
}

export function buildScheduleDayColumns(options: {
  onPreview: (day: ScheduleDayEntry) => void
  onPrint: (day: ScheduleDayEntry) => void
}): DataTableColumnDef<ScheduleDayEntry>[] {
  return [
    {
      id: 'date',
      header: 'Hari, Tanggal',
      meta: {
        mobile: 'title',
        mobileValue: (row: ScheduleDayEntry) =>
          formatDate(row.startsAt, 'weekdayLong'),
        sortValue: (row: ScheduleDayEntry) => row.startsAt,
      },
      cell: ({ row }) => formatDate(row.original.startsAt, 'weekdayLong'),
    },
    {
      id: 'start',
      header: 'Jam Mulai',
      meta: {
        align: 'center',
        mobileValue: (row: ScheduleDayEntry) => formatTime(row.startsAt),
        sortValue: (row: ScheduleDayEntry) => row.startsAt,
      },
      cell: ({ row }) => formatTime(row.original.startsAt),
    },
    {
      id: 'end',
      header: 'Jam Selesai',
      meta: {
        align: 'center',
        mobileValue: (row: ScheduleDayEntry) => formatTime(row.endsAt),
        sortValue: (row: ScheduleDayEntry) => row.endsAt,
      },
      cell: ({ row }) => formatTime(row.original.endsAt),
    },
    {
      id: 'subjects',
      header: 'Jumlah Mata Pelajaran',
      meta: {
        align: 'center',
        mobileValue: (row: ScheduleDayEntry) => row.subjectCount,
      },
      cell: ({ row }) => String(row.original.subjectCount),
    },
    {
      id: 'classes',
      header: 'Jumlah Kelas',
      meta: {
        align: 'center',
        mobileValue: (row: ScheduleDayEntry) => row.classCount,
      },
      cell: ({ row }) => String(row.original.classCount),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          viewLabel: 'Pratinjau',
          hideEdit: true,
          hideDelete: true,
          items: [
            {
              label: 'Cetak',
              icon: Printer,
              onClick: () => options.onPrint(row.original),
            },
          ],
          onView: () => options.onPreview(row.original),
        }),
    },
  ]
}
