import { h } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  eventStatusLabel,
  eventStatusVariant,
  type ExamEvent,
} from '@/features/exam-event/types'
import { examTypeLabel } from '@/features/exam-shared/examType'

export const NO_PERIOD = 'none'

const longDate = (event: ExamEvent, iso: string): string =>
  event.id === NO_PERIOD
    ? '-'
    : new Intl.DateTimeFormat('id-ID', {
        timeZone: 'Asia/Jakarta',
        dateStyle: 'long',
      }).format(new Date(iso))

export function buildActivityPeriodColumns(options: {
  countOf: (id: string) => number
  onOpen: (id: string) => void
}): DataTableColumnDef<ExamEvent>[] {
  return [
    {
      id: 'type',
      header: 'Jenis',
      meta: {
        align: 'center',
        mobileLabel: 'Jenis',
        mobileValue: (row: ExamEvent) =>
          row.id === NO_PERIOD ? '-' : examTypeLabel(row.type),
      },
      cell: ({ row }) =>
        row.original.id === NO_PERIOD ? '-' : examTypeLabel(row.original.type),
    },
    {
      id: 'name',
      header: 'Periode Ujian',
      meta: {
        align: 'left',
        strong: true,
        mobile: 'title',
        mobileValue: (row: ExamEvent) => row.name,
      },
      cell: ({ row }) => row.original.name,
    },
    {
      id: 'startDate',
      header: 'Tanggal Mulai',
      meta: {
        align: 'center',
        mobileLabel: 'Tanggal Mulai',
        mobileValue: (row: ExamEvent) => longDate(row, row.startsAt),
      },
      cell: ({ row }) => longDate(row.original, row.original.startsAt),
    },
    {
      id: 'endDate',
      header: 'Tanggal Selesai',
      meta: {
        align: 'center',
        mobileLabel: 'Tanggal Selesai',
        mobileValue: (row: ExamEvent) => longDate(row, row.endsAt),
      },
      cell: ({ row }) => longDate(row.original, row.original.endsAt),
    },
    {
      id: 'count',
      header: 'Jumlah Kegiatan',
      meta: {
        align: 'center',
        mobileLabel: 'Jumlah Kegiatan',
        mobileValue: (row: ExamEvent) => options.countOf(row.id),
      },
      cell: ({ row }) => String(options.countOf(row.original.id)),
    },
    {
      id: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: ExamEvent) =>
          row.id === NO_PERIOD ? '-' : eventStatusLabel(row.status),
      },
      cell: ({ row }) =>
        row.original.id === NO_PERIOD
          ? '-'
          : h(Badge, { variant: eventStatusVariant(row.original.status) }, () =>
              eventStatusLabel(row.original.status),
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
          onManage: () => options.onOpen(row.original.id),
        }),
    },
  ]
}
