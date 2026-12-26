import {
  formatDate,
  toDateInput,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Printer } from '@lucide/vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import type { RoomReportSummary } from '@/features/exam-room/types'
import { formatPrintRange } from '../format'
import type { PrintPackRoom } from '../types'
import { scanColumn, scanItems, type ScanActions } from './attendanceScanCells'

export interface StaffDayEntry {
  id: string
  startsAt: string
  rooms: PrintPackRoom[]
  supervisorCount: number
}

export interface BuiltStaffSheet {
  key: string
  date: string
  supervisors: {
    key: string
    name: string | null
    roomName: string
    subject: string
    time: string
    startsAt: string
  }[]
  technicians: {
    key: string
    name: string | null
    roomName: string
    time: string
  }[]
}

export function daysOfStaffRooms(rooms: PrintPackRoom[]): StaffDayEntry[] {
  const map = new Map<string, StaffDayEntry>()
  for (const room of rooms) {
    const keys = new Set(
      room.supervisors.map((slot) => toDateInput(slot.startsAt)),
    )
    for (const key of keys) {
      const firstSlot = room.supervisors.find(
        (slot) => toDateInput(slot.startsAt) === key,
      )
      if (!firstSlot) continue
      const entry = map.get(key) ?? {
        id: key,
        startsAt: firstSlot.startsAt,
        rooms: [],
        supervisorCount: 0,
      }
      entry.rooms.push(room)
      map.set(key, entry)
    }
  }
  for (const entry of map.values()) {
    entry.rooms.sort((a, b) => a.name.localeCompare(b.name, 'id'))
    entry.supervisorCount = entry.rooms.reduce(
      (sum, room) =>
        sum +
        room.supervisors.filter(
          (slot) => toDateInput(slot.startsAt) === entry.id,
        ).length,
      0,
    )
  }
  return [...map.values()].sort((a, b) => a.id.localeCompare(b.id))
}

export function buildStaffSheet(
  day: StaffDayEntry,
  reportRows: RoomReportSummary[],
): BuiltStaffSheet {
  const ownRooms = new Set(day.rooms.map((room) => room.id))
  const rows = [
    ...new Map(
      reportRows
        .filter(
          (row) =>
            ownRooms.has(row.roomId) && toDateInput(row.startsAt) === day.id,
        )
        .map((row) => [row.slotId, row]),
    ).values(),
  ]
  const supervisors = rows
    .map((row) => ({
      key: `${row.roomId}-${row.slotId}`,
      name: row.supervisorName ?? null,
      roomName: row.roomName,
      subject:
        row.subjectNames.length === 0 ? '-' : row.subjectNames.join(', '),
      time: formatPrintRange(row.startsAt, row.endsAt),
      startsAt: row.startsAt,
    }))
    .sort(
      (a, b) =>
        a.startsAt.localeCompare(b.startsAt) ||
        a.roomName.localeCompare(b.roomName, 'id'),
    )
  const roomIds = [...new Set(rows.map((row) => row.roomId))]
  const technicians = roomIds
    .map((roomId) => {
      const room = day.rooms.find((item) => item.id === roomId)
      if (room?.technician == null) return null
      const slots = rows
        .filter((row) => row.roomId === roomId)
        .sort((a, b) => a.startsAt.localeCompare(b.startsAt))
      const startsAt = slots[0]?.startsAt
      const endsAt = slots[slots.length - 1]?.endsAt
      return {
        key: room.id,
        name: room.technician.name,
        roomName: room.name,
        time:
          startsAt === undefined || endsAt === undefined
            ? '-'
            : formatPrintRange(startsAt, endsAt),
      }
    })
    .filter(
      (row): row is BuiltStaffSheet['technicians'][number] => row !== null,
    )
    .sort((a, b) => a.roomName.localeCompare(b.roomName, 'id'))
  return {
    key: day.id,
    date: formatDate(day.startsAt, 'weekdayLong'),
    supervisors,
    technicians,
  }
}

export function buildStaffDayColumns(
  options: ScanActions<StaffDayEntry> & {
    onPreview: (day: StaffDayEntry) => void
    onPrint: (day: StaffDayEntry) => void
  },
): DataTableColumnDef<StaffDayEntry>[] {
  return [
    {
      id: 'date',
      header: 'Tanggal',
      meta: {
        mobile: 'title',
        mobileValue: (row: StaffDayEntry) => formatDate(row.startsAt),
        sortValue: (row: StaffDayEntry) => row.startsAt,
      },
      cell: ({ row }) => formatDate(row.original.startsAt),
    },
    {
      id: 'rooms',
      header: 'Ruangan',
      meta: {
        align: 'center',
        mobileValue: (row: StaffDayEntry) => row.rooms.length,
      },
      cell: ({ row }) => String(row.original.rooms.length),
    },
    {
      id: 'supervisors',
      header: 'Pengawas',
      meta: {
        align: 'center',
        mobileValue: (row: StaffDayEntry) => row.supervisorCount,
      },
      cell: ({ row }) => String(row.original.supervisorCount),
    },
    scanColumn(options),
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          manageLabel: 'Pratinjau',
          hideEdit: true,
          hideDelete: true,
          items: [
            {
              label: 'Cetak',
              icon: Printer,
              onClick: () => options.onPrint(row.original),
            },
            ...scanItems(row.original, options),
          ],
          onManage: () => options.onPreview(row.original),
        }),
    },
  ]
}
