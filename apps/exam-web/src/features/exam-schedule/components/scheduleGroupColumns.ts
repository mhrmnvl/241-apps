import { h } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import type { ExamEvent } from '@/features/exam-event/types'
import { examTypeLabel } from '../types'
import type { DayGroup, PeriodGroup } from '../utils/groupSchedules'
import type { ExamSchedule } from '../types'

const manageCell = (open: () => void) =>
  h(ActionCell, {
    manageLabel: 'Lihat',
    hideEdit: true,
    hideDelete: true,
    onManage: open,
  })

const clock = (iso: string): string =>
  new Intl.DateTimeFormat('id-ID', {
    timeZone: 'Asia/Jakarta',
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
  }).format(new Date(iso))

const fullDate = (iso: string): string =>
  new Intl.DateTimeFormat('id-ID', {
    timeZone: 'Asia/Jakarta',
    dateStyle: 'full',
  }).format(new Date(iso))

export function buildPeriodColumns(options: {
  eventOf: (id: string) => ExamEvent | undefined
  periodName: (id: string) => string
  onOpen: (id: string) => void
}): DataTableColumnDef<PeriodGroup>[] {
  return [
    {
      id: 'type',
      header: 'Jenis',
      meta: {
        align: 'center',
        mobileLabel: 'Jenis',
        mobileValue: (row: PeriodGroup) => {
          const event = options.eventOf(row.id)
          return event ? examTypeLabel(event.type) : '-'
        },
      },
      cell: ({ row }) => {
        const event = options.eventOf(row.original.id)
        return event ? examTypeLabel(event.type) : '-'
      },
    },
    {
      id: 'name',
      header: 'Periode Ujian',
      meta: {
        align: 'left',
        strong: true,
        mobile: 'title',
        mobileValue: (row: PeriodGroup) => options.periodName(row.id),
      },
      cell: ({ row }) => options.periodName(row.original.id),
    },
    {
      id: 'days',
      header: 'Jumlah Hari',
      meta: {
        align: 'center',
        mobileLabel: 'Jumlah Hari',
        mobileValue: (row: PeriodGroup) => row.dayCount,
      },
      cell: ({ row }) => String(row.original.dayCount),
    },
    {
      id: 'count',
      header: 'Jumlah Jadwal',
      meta: {
        align: 'center',
        mobileLabel: 'Jumlah Jadwal',
        mobileValue: (row: PeriodGroup) => row.scheduleCount,
      },
      cell: ({ row }) => String(row.original.scheduleCount),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => manageCell(() => options.onOpen(row.original.id)),
    },
  ]
}

export function buildDayColumns(options: {
  subjectName: (schedule: ExamSchedule) => string
  onOpen: (dayId: string) => void
}): DataTableColumnDef<DayGroup>[] {
  const subjectCountOf = (day: DayGroup): number =>
    new Set(day.schedules.map((item) => options.subjectName(item))).size

  return [
    {
      id: 'date',
      header: 'Hari, Tanggal',
      meta: {
        mobile: 'title',
        mobileValue: (row: DayGroup) => fullDate(row.startsAt),
        sortValue: (row: DayGroup) => row.startsAt,
      },
      cell: ({ row }) => fullDate(row.original.startsAt),
    },
    {
      id: 'start',
      header: 'Jam Mulai',
      meta: {
        align: 'center',
        mobileLabel: 'Jam Mulai',
        mobileValue: (row: DayGroup) => clock(row.startsAt),
        sortValue: (row: DayGroup) => row.startsAt,
      },
      cell: ({ row }) => clock(row.original.startsAt),
    },
    {
      id: 'end',
      header: 'Jam Selesai',
      meta: {
        align: 'center',
        mobileLabel: 'Jam Selesai',
        mobileValue: (row: DayGroup) => clock(row.endsAt),
        sortValue: (row: DayGroup) => row.endsAt,
      },
      cell: ({ row }) => clock(row.original.endsAt),
    },
    {
      id: 'subjects',
      header: 'Jumlah Mata Pelajaran',
      meta: {
        align: 'center',
        mobileLabel: 'Jumlah Mata Pelajaran',
        mobileValue: (row: DayGroup) => subjectCountOf(row),
      },
      cell: ({ row }) => String(subjectCountOf(row.original)),
    },
    {
      id: 'count',
      header: 'Jumlah Jadwal',
      meta: {
        align: 'center',
        mobileLabel: 'Jumlah Jadwal',
        mobileValue: (row: DayGroup) => row.scheduleCount,
      },
      cell: ({ row }) => String(row.original.scheduleCount),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => manageCell(() => options.onOpen(row.original.id)),
    },
  ]
}
