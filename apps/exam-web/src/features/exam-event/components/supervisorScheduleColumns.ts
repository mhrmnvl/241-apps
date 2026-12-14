import { h } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type {
  DayGroup,
  RoomReportSummary,
  SubjectGroup,
} from '@/features/exam-shared/reportHierarchy'

const dateFormat = new Intl.DateTimeFormat('id-ID', { dateStyle: 'long' })
const timeFormat = new Intl.DateTimeFormat('id-ID', {
  hour: '2-digit',
  minute: '2-digit',
  hour12: false,
})

export const formatScheduleDate = (iso: string): string =>
  dateFormat.format(new Date(iso))

export const formatScheduleClock = (iso: string): string =>
  timeFormat.format(new Date(iso))

const slotKey = (row: RoomReportSummary) => `${row.roomId}-${row.slotId}`

function fillText(rows: RoomReportSummary[]): string {
  const slots = new Map(rows.map((row) => [slotKey(row), row]))
  const filled = [...slots.values()].filter(
    (row) => row.supervisorName !== null,
  ).length
  return `${filled}/${slots.size}`
}

const dayRooms = (day: DayGroup): RoomReportSummary[] =>
  day.subjects.flatMap((subject) => subject.rooms)

const manageCell = (open: () => void) =>
  h(ActionCell, {
    manageLabel: 'Lihat',
    hideEdit: true,
    hideDelete: true,
    onManage: open,
  })

export function buildSupervisorDayColumns(
  onNavigate: (day: string, subject: string | null) => void,
): DataTableColumnDef<DayGroup>[] {
  return [
    {
      id: 'date',
      header: 'Tanggal',
      meta: {
        mobile: 'title',
        mobileValue: (row: DayGroup) => formatScheduleDate(row.startsAt),
      },
      cell: ({ row }) => formatScheduleDate(row.original.startsAt),
    },
    {
      id: 'subjects',
      header: 'Jumlah Mata Pelajaran',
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
      id: 'filled',
      header: 'Pengawas',
      meta: {
        align: 'center',
        mobileValue: (row: DayGroup) => fillText(dayRooms(row)),
      },
      cell: ({ row }) => fillText(dayRooms(row.original)),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => manageCell(() => onNavigate(row.original.id, null)),
    },
  ]
}

export function buildSupervisorSubjectColumns(
  onNavigate: (day: string, subject: string) => void,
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
        mobileValue: (row: SubjectGroup) => formatScheduleClock(row.startsAt),
        sortValue: (row: SubjectGroup) => row.startsAt,
      },
      cell: ({ row }) => formatScheduleClock(row.original.startsAt),
    },
    {
      id: 'end',
      header: 'Jam Selesai',
      meta: {
        align: 'center',
        mobileValue: (row: SubjectGroup) => formatScheduleClock(row.endsAt),
        sortValue: (row: SubjectGroup) => row.endsAt,
      },
      cell: ({ row }) => formatScheduleClock(row.original.endsAt),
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
      id: 'filled',
      header: 'Pengawas',
      meta: {
        align: 'center',
        mobileValue: (row: SubjectGroup) => fillText(row.rooms),
      },
      cell: ({ row }) => fillText(row.original.rooms),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        manageCell(() => onNavigate(row.original.dayKey, row.original.id)),
    },
  ]
}

export function buildSupervisorRoomColumns(
  canSubstitute: boolean,
  onSubstitute: (row: RoomReportSummary) => void,
): DataTableColumnDef<RoomReportSummary>[] {
  return [
    {
      id: 'room',
      header: 'Ruangan',
      meta: {
        align: 'center',
        mobile: 'title',
        mobileValue: (row: RoomReportSummary) => row.roomName,
      },
      cell: ({ row }) => row.original.roomName,
    },
    {
      id: 'start',
      header: 'Jam Mulai',
      meta: {
        align: 'center',
        mobileValue: (row: RoomReportSummary) =>
          formatScheduleClock(row.startsAt),
        sortValue: (row: RoomReportSummary) => row.startsAt,
      },
      cell: ({ row }) => formatScheduleClock(row.original.startsAt),
    },
    {
      id: 'end',
      header: 'Jam Selesai',
      meta: {
        align: 'center',
        mobileValue: (row: RoomReportSummary) =>
          formatScheduleClock(row.endsAt),
        sortValue: (row: RoomReportSummary) => row.endsAt,
      },
      cell: ({ row }) => formatScheduleClock(row.original.endsAt),
    },
    {
      id: 'supervisor',
      header: 'Pengawas',
      meta: {
        mobileValue: (row: RoomReportSummary) =>
          row.supervisorName ?? 'Belum ditentukan',
      },
      cell: ({ row }) =>
        row.original.supervisorName ??
        h(Badge, { variant: 'warning' }, () => 'Belum ditentukan'),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        canSubstitute
          ? h(ActionCell, {
              editLabel: 'Ubah',
              hideDelete: true,
              onEdit: () => onSubstitute(row.original),
            })
          : null,
    },
  ]
}
