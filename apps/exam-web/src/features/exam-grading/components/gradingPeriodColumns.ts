import { h } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import type { GradingSchedule } from '../types'
import type { GradingEventOption } from '../composables/useGradingLists'
import {
  gradingProgress,
  progressRank,
  withSortValues,
} from '../utils/sortRows'
import { gradingProgressColumn } from './gradingProgressColumn'

export const sumOf = (
  rows: GradingSchedule[],
  key: 'sessions' | 'awaitingGrading',
) => rows.reduce((total, row) => total + row[key], 0)

export const progressOfRows = (rows: GradingSchedule[]) =>
  gradingProgress(sumOf(rows, 'sessions'), sumOf(rows, 'awaitingGrading'))

export const dateText = (iso: string) =>
  new Intl.DateTimeFormat('id-ID', { dateStyle: 'long' }).format(new Date(iso))

export const clock = (iso: string) =>
  new Intl.DateTimeFormat('id-ID', {
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
  })
    .format(new Date(iso))
    .replace('.', ':')

export function withProgress<T extends object>(
  columns: DataTableColumnDef<T>[],
  progressOf: (row: T) => ReturnType<typeof gradingProgress>,
): DataTableColumnDef<T>[] {
  const at = columns.findIndex((column) => column.id === 'actions')
  const next = [...columns]
  next.splice(
    at === -1 ? next.length : at,
    0,
    gradingProgressColumn(progressOf),
  )
  return next
}

export function buildPeriodColumns(options: {
  schedulesOf: (id: string) => GradingSchedule[]
  onOpen: (row: GradingEventOption) => void
}): DataTableColumnDef<GradingEventOption>[] {
  const cols: DataTableColumnDef<GradingEventOption>[] = [
    {
      id: 'name',
      header: 'Periode Ujian',
      meta: {
        mobile: 'title',
        mobileValue: (row: GradingEventOption) => row.name,
      },
      cell: ({ row }) => row.original.name,
    },
    {
      id: 'start',
      header: 'Tanggal Mulai',
      meta: {
        align: 'center',
        mobileValue: (row: GradingEventOption) => dateText(row.startsAt),
        sortValue: (row: GradingEventOption) => row.startsAt,
      },
      cell: ({ row }) => dateText(row.original.startsAt),
    },
    {
      id: 'end',
      header: 'Tanggal Selesai',
      meta: {
        align: 'center',
        mobileValue: (row: GradingEventOption) => dateText(row.endsAt),
        sortValue: (row: GradingEventOption) => row.endsAt,
      },
      cell: ({ row }) => dateText(row.original.endsAt),
    },
    {
      id: 'awaiting',
      header: 'Perlu Dinilai',
      meta: {
        align: 'center',
        mobileValue: (row: GradingEventOption) =>
          sumOf(options.schedulesOf(row.id), 'awaitingGrading'),
      },
      cell: ({ row }) =>
        String(sumOf(options.schedulesOf(row.original.id), 'awaitingGrading')),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          viewLabel: 'Buka',
          hideEdit: true,
          hideDelete: true,
          onView: () => options.onOpen(row.original),
        }),
    },
  ]
  return withSortValues(
    withProgress(cols, (row) => progressOfRows(options.schedulesOf(row.id))),
    {
      name: (row) => row.name,
      start: (row) => row.startsAt,
      end: (row) => row.endsAt,
      awaiting: (row) => sumOf(options.schedulesOf(row.id), 'awaitingGrading'),
      progress: (row) =>
        progressRank(progressOfRows(options.schedulesOf(row.id))),
    },
  )
}
