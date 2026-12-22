import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import type {
  DayGroup,
  SubjectGroup,
} from '@/features/exam-shared/reportHierarchy'

const dayLabel = (day: DayGroup): string => formatDate(day.startsAt)

export function buildMonitorDayColumns(options: {
  onOpen: (row: DayGroup) => void
}): DataTableColumnDef<DayGroup>[] {
  return [
    {
      id: 'date',
      header: 'Tanggal',
      meta: {
        strong: true,
        mobile: 'title',
        mobileValue: (row: DayGroup) => dayLabel(row),
      },
      cell: ({ row }) => dayLabel(row.original),
    },
    {
      id: 'subjects',
      header: 'Mata Pelajaran',
      meta: {
        align: 'center',
        mobileValue: (row: DayGroup) => row.subjectCount,
      },
      cell: ({ row }) => String(row.original.subjectCount),
    },
    {
      id: 'rooms',
      header: 'Jumlah Ruang',
      meta: {
        align: 'center',
        mobileValue: (row: DayGroup) => row.roomCount,
      },
      cell: ({ row }) => String(row.original.roomCount),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          viewLabel: 'Lihat',
          hideEdit: true,
          hideDelete: true,
          onView: () => options.onOpen(row.original),
        }),
    },
  ]
}

export function buildMonitorSubjectColumns(options: {
  onOpen: (row: SubjectGroup) => void
}): DataTableColumnDef<SubjectGroup>[] {
  return [
    {
      id: 'subject',
      header: 'Mata Pelajaran',
      meta: {
        strong: true,
        mobile: 'title',
        mobileValue: (row: SubjectGroup) => row.subjectName,
      },
      cell: ({ row }) => row.original.subjectName,
    },
    {
      id: 'start',
      header: 'Jam Mulai',
      meta: {
        align: 'center',
        mobileValue: (row: SubjectGroup) => formatTime(row.startsAt),
        sortValue: (row: SubjectGroup) => row.startsAt,
      },
      cell: ({ row }) => formatTime(row.original.startsAt),
    },
    {
      id: 'end',
      header: 'Jam Selesai',
      meta: {
        align: 'center',
        mobileValue: (row: SubjectGroup) => formatTime(row.endsAt),
        sortValue: (row: SubjectGroup) => row.endsAt,
      },
      cell: ({ row }) => formatTime(row.original.endsAt),
    },
    {
      id: 'rooms',
      header: 'Jumlah Ruang',
      meta: {
        align: 'center',
        mobileValue: (row: SubjectGroup) => row.roomCount,
      },
      cell: ({ row }) => String(row.original.roomCount),
    },
    {
      id: 'participants',
      header: 'Jumlah Peserta',
      meta: {
        align: 'center',
        mobileValue: (row: SubjectGroup) => row.participantCount,
      },
      cell: ({ row }) => String(row.original.participantCount),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          viewLabel: 'Lihat',
          hideEdit: true,
          hideDelete: true,
          onView: () => options.onOpen(row.original),
        }),
    },
  ]
}
