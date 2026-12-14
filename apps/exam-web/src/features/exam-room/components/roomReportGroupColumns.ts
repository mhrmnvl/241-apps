import { h, type Component } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Printer, Send } from '@lucide/vue'
import type { DayGroup, SubjectGroup } from '../composables/useReportHierarchy'
import { draftsOf } from '../composables/useReportSubmission'
import type { RoomReportSummary } from '../types'

const dateFormat = new Intl.DateTimeFormat('id-ID', { dateStyle: 'long' })
const timeFormat = new Intl.DateTimeFormat('id-ID', {
  hour: '2-digit',
  minute: '2-digit',
  hour12: false,
})

const clock = (iso: string): string => timeFormat.format(new Date(iso))
const num = (value: number) => h('span', String(value))

export interface NodeActions<T> {
  onOpen: (row: T) => void
  onPrint?: (row: T) => void
  onSubmit?: (row: T) => void
  onDownload?: (row: T) => void
  onReplace?: (row: T) => void
  canReplace?: boolean
}

export interface ReportActionItem {
  label: string
  icon: Component
  disabled?: boolean
  onClick: () => void
}

const subjectRooms = (row: SubjectGroup): RoomReportSummary[] => row.rooms
const dayRooms = (row: DayGroup): RoomReportSummary[] =>
  row.subjects.flatMap(subjectRooms)

export const reportActionCell = <T>(
  row: T,
  options: NodeActions<T>,
  hasDraft: boolean,
  extra: ReportActionItem[] = [],
) =>
  h(ActionCell, {
    manageLabel: 'Lihat',
    hideEdit: true,
    hideDelete: true,
    items: [
      ...(options.onPrint
        ? [
            {
              label: 'Cetak',
              icon: Printer,
              onClick: () => options.onPrint?.(row),
            },
          ]
        : []),
      ...(options.onSubmit
        ? [
            {
              label: 'Serahkan',
              icon: Send,
              disabled: !hasDraft,
              onClick: () => options.onSubmit?.(row),
            },
          ]
        : []),
      ...extra,
    ],
    onManage: () => options.onOpen(row),
  })

export function buildDayColumns(
  options: NodeActions<DayGroup>,
): DataTableColumnDef<DayGroup>[] {
  return [
    {
      id: 'date',
      header: 'Tanggal',
      meta: {
        mobile: 'title',
        mobileValue: (row: DayGroup) =>
          dateFormat.format(new Date(row.startsAt)),
      },
      cell: ({ row }) => dateFormat.format(new Date(row.original.startsAt)),
    },
    {
      id: 'subjects',
      header: 'Mata Pelajaran',
      meta: {
        align: 'center',
        mobileValue: (row: DayGroup) => row.subjectCount,
      },
      cell: ({ row }) => num(row.original.subjectCount),
    },
    {
      id: 'rooms',
      header: 'Jumlah Ruang',
      meta: { align: 'center', mobileValue: (row: DayGroup) => row.roomCount },
      cell: ({ row }) => num(row.original.roomCount),
    },
    {
      id: 'status',
      header: 'Status',
      meta: { align: 'center', mobileValue: (row: DayGroup) => row.summary },
      cell: ({ row }) => row.original.summary,
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        reportActionCell(
          row.original,
          options,
          draftsOf(dayRooms(row.original)).length > 0,
        ),
    },
  ]
}

export function buildSubjectColumns(
  options: NodeActions<SubjectGroup>,
): DataTableColumnDef<SubjectGroup>[] {
  return [
    {
      id: 'subject',
      header: 'Mata Pelajaran',
      meta: {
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
        mobileValue: (row: SubjectGroup) => clock(row.startsAt),
        sortValue: (row: SubjectGroup) => row.startsAt,
      },
      cell: ({ row }) => h('span', clock(row.original.startsAt)),
    },
    {
      id: 'end',
      header: 'Jam Selesai',
      meta: {
        align: 'center',
        mobileValue: (row: SubjectGroup) => clock(row.endsAt),
        sortValue: (row: SubjectGroup) => row.endsAt,
      },
      cell: ({ row }) => h('span', clock(row.original.endsAt)),
    },
    {
      id: 'rooms',
      header: 'Jumlah Ruang',
      meta: {
        align: 'center',
        mobileValue: (row: SubjectGroup) => row.roomCount,
      },
      cell: ({ row }) => num(row.original.roomCount),
    },
    {
      id: 'participants',
      header: 'Jumlah Peserta',
      meta: {
        align: 'center',
        mobileValue: (row: SubjectGroup) => row.participantCount,
      },
      cell: ({ row }) => num(row.original.participantCount),
    },
    {
      id: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileValue: (row: SubjectGroup) => row.summary,
      },
      cell: ({ row }) => row.original.summary,
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        reportActionCell(
          row.original,
          options,
          draftsOf(subjectRooms(row.original)).length > 0,
        ),
    },
  ]
}
