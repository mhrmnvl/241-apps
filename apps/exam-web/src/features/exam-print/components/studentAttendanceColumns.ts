import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Printer } from '@lucide/vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import type {
  AttendanceDay,
  AttendanceRoom,
  AttendanceSubject,
} from '../utils/attendanceUnits'
import { scanColumn, scanItems, type ScanActions } from './attendanceScanCells'

const printItem = (onClick: () => void) => ({
  label: 'Cetak',
  icon: Printer,
  onClick,
})

export function buildAttendanceDayColumns(options: {
  onOpen: (day: AttendanceDay) => void
  onPrint: (day: AttendanceDay) => void
}): DataTableColumnDef<AttendanceDay>[] {
  return [
    {
      id: 'date',
      header: 'Tanggal',
      meta: {
        mobile: 'title',
        mobileValue: (row: AttendanceDay) => formatDate(row.startsAt),
        sortValue: (row: AttendanceDay) => row.startsAt,
      },
      cell: ({ row }) => formatDate(row.original.startsAt),
    },
    {
      id: 'subjects',
      header: 'Jumlah Mata Pelajaran',
      meta: {
        align: 'center',
        mobileValue: (row: AttendanceDay) => row.subjectCount,
      },
      cell: ({ row }) => String(row.original.subjectCount),
    },
    {
      id: 'rooms',
      header: 'Jumlah Ruang',
      meta: {
        align: 'center',
        mobileValue: (row: AttendanceDay) => row.roomCount,
      },
      cell: ({ row }) => String(row.original.roomCount),
    },
    {
      id: 'students',
      header: 'Jumlah Peserta',
      meta: {
        align: 'center',
        mobileValue: (row: AttendanceDay) => row.studentCount,
      },
      cell: ({ row }) => String(row.original.studentCount),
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

export function buildAttendanceSubjectColumns(options: {
  onOpen: (subject: AttendanceSubject) => void
  onPrint: (subject: AttendanceSubject) => void
}): DataTableColumnDef<AttendanceSubject>[] {
  return [
    {
      id: 'subject',
      header: 'Mata Pelajaran',
      meta: {
        mobile: 'title',
        mobileValue: (row: AttendanceSubject) => row.subject,
      },
      cell: ({ row }) => row.original.subject,
    },
    {
      id: 'start',
      header: 'Jam Mulai',
      meta: {
        align: 'center',
        mobileValue: (row: AttendanceSubject) => formatTime(row.startsAt),
        sortValue: (row: AttendanceSubject) => row.startsAt,
      },
      cell: ({ row }) => formatTime(row.original.startsAt),
    },
    {
      id: 'end',
      header: 'Jam Selesai',
      meta: {
        align: 'center',
        mobileValue: (row: AttendanceSubject) => formatTime(row.endsAt),
        sortValue: (row: AttendanceSubject) => row.endsAt,
      },
      cell: ({ row }) => formatTime(row.original.endsAt),
    },
    {
      id: 'rooms',
      header: 'Jumlah Ruang',
      meta: {
        align: 'center',
        mobileValue: (row: AttendanceSubject) => row.roomCount,
      },
      cell: ({ row }) => String(row.original.roomCount),
    },
    {
      id: 'students',
      header: 'Jumlah Peserta',
      meta: {
        align: 'center',
        mobileValue: (row: AttendanceSubject) => row.studentCount,
      },
      cell: ({ row }) => String(row.original.studentCount),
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

export function buildAttendanceRoomColumns(
  options: ScanActions<AttendanceRoom> & {
    onPreview: (room: AttendanceRoom) => void
    onPrint: (room: AttendanceRoom) => void
  },
): DataTableColumnDef<AttendanceRoom>[] {
  return [
    {
      id: 'room',
      header: 'Ruangan',
      meta: {
        align: 'center',
        mobile: 'title',
        mobileValue: (row: AttendanceRoom) => row.roomName,
      },
      cell: ({ row }) => row.original.roomName,
    },
    {
      id: 'students',
      header: 'Jumlah Peserta',
      meta: {
        align: 'center',
        mobileValue: (row: AttendanceRoom) => row.students.length,
      },
      cell: ({ row }) => String(row.original.students.length),
    },
    {
      id: 'supervisor',
      header: 'Pengawas',
      meta: {
        mobileValue: (row: AttendanceRoom) => row.supervisorName ?? '-',
      },
      cell: ({ row }) => row.original.supervisorName ?? '-',
    },
    scanColumn(options),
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
            printItem(() => options.onPrint(row.original)),
            ...(row.original.slotId === null
              ? []
              : scanItems(row.original, options)),
          ],
          onView: () => options.onPreview(row.original),
        }),
    },
  ]
}
