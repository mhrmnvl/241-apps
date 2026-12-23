import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Printer } from '@lucide/vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import type {
  GradingDayNode,
  GradingSubjectNode,
} from '../utils/gradingSheetTree'

const printItem = (onClick: () => void) => ({
  label: 'Cetak',
  icon: Printer,
  onClick,
})

export function buildGradingDayColumns(options: {
  onOpen: (day: GradingDayNode) => void
  onPrint: (day: GradingDayNode) => void
}): DataTableColumnDef<GradingDayNode>[] {
  return [
    {
      id: 'date',
      header: 'Tanggal',
      meta: {
        mobile: 'title',
        mobileValue: (row: GradingDayNode) =>
          formatDate(row.startsAt, 'weekdayLong'),
        sortValue: (row: GradingDayNode) => row.startsAt,
      },
      cell: ({ row }) => formatDate(row.original.startsAt, 'weekdayLong'),
    },
    {
      id: 'subjects',
      header: 'Jumlah Mata Pelajaran',
      meta: {
        align: 'center',
        mobileValue: (row: GradingDayNode) => row.subjects.length,
      },
      cell: ({ row }) => String(row.original.subjects.length),
    },
    {
      id: 'classes',
      header: 'Jumlah Kelas',
      meta: {
        align: 'center',
        mobileValue: (row: GradingDayNode) =>
          row.subjects.reduce((sum, item) => sum + item.classes.length, 0),
      },
      cell: ({ row }) =>
        String(
          row.original.subjects.reduce(
            (sum, item) => sum + item.classes.length,
            0,
          ),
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

export function buildGradingSubjectColumns(options: {
  onOpen: (subject: GradingSubjectNode) => void
  onPrint: (subject: GradingSubjectNode) => void
}): DataTableColumnDef<GradingSubjectNode>[] {
  return [
    {
      id: 'subject',
      header: 'Mata Pelajaran',
      meta: {
        mobile: 'title',
        mobileValue: (row: GradingSubjectNode) => row.subject,
      },
      cell: ({ row }) => row.original.subject,
    },
    {
      id: 'start',
      header: 'Jam Mulai',
      meta: {
        align: 'center',
        mobileValue: (row: GradingSubjectNode) => formatTime(row.startsAt),
        sortValue: (row: GradingSubjectNode) => row.startsAt,
      },
      cell: ({ row }) => formatTime(row.original.startsAt),
    },
    {
      id: 'end',
      header: 'Jam Selesai',
      meta: {
        align: 'center',
        mobileValue: (row: GradingSubjectNode) => formatTime(row.endsAt),
        sortValue: (row: GradingSubjectNode) => row.endsAt,
      },
      cell: ({ row }) => formatTime(row.original.endsAt),
    },
    {
      id: 'classes',
      header: 'Jumlah Kelas',
      meta: {
        align: 'center',
        mobileValue: (row: GradingSubjectNode) => row.classes.length,
      },
      cell: ({ row }) => String(row.original.classes.length),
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
