import { h } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { RoomSlotPhase } from './roomOverviewColumns'
import {
  formatAssignedDate,
  formatAssignedDay,
  formatAssignedTime,
  type MyAssignedRoomRow,
} from './myAssignedRoomRows'

export {
  buildMyAssignedRoomRows,
  formatAssignedDate,
  formatAssignedDay,
  formatAssignedTime,
  localDayKey,
  pickDefaultAssignedDay,
  type MyAssignedRoomRow,
} from './myAssignedRoomRows'

const PHASE_LABEL: Record<RoomSlotPhase, string> = {
  ACTIVE: 'Berlangsung',
  WAITING: 'Menunggu',
  FINISHED: 'Selesai',
}

const PHASE_VARIANT: Record<
  RoomSlotPhase,
  'default' | 'outline' | 'secondary'
> = {
  ACTIVE: 'default',
  WAITING: 'outline',
  FINISHED: 'secondary',
}

export function buildMyAssignedRoomColumns(
  onOpen: (row: MyAssignedRoomRow) => void,
): DataTableColumnDef<MyAssignedRoomRow>[] {
  return [
    {
      id: 'no',
      header: 'No',
      size: 48,
      enableSorting: false,
      meta: { align: 'center', mobile: 'hide', fixed: true },
      cell: ({ row }) => String(row.index + 1),
    },
    {
      id: 'room',
      header: 'Ruangan',
      meta: {
        strong: true,
        mobile: 'title',
        mobileLabel: 'Ruangan',
        mobileValue: (row: MyAssignedRoomRow) => row.name,
      },
      cell: ({ row }) => row.original.name,
    },
    {
      id: 'subject',
      header: 'Mata Pelajaran',
      meta: {
        align: 'left',
        mobileLabel: 'Mata Pelajaran',
        mobileValue: (row: MyAssignedRoomRow) => row.subject,
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'block min-w-44 whitespace-normal break-words' },
          row.original.subject,
        ),
    },
    {
      id: 'day',
      header: 'Hari',
      size: 100,
      meta: {
        align: 'center',
        mobileLabel: 'Hari',
        mobileValue: (row: MyAssignedRoomRow) =>
          formatAssignedDay(row.startsAt),
      },
      cell: ({ row }) => formatAssignedDay(row.original.startsAt),
    },
    {
      id: 'date',
      header: 'Tanggal',
      size: 124,
      meta: {
        align: 'center',
        mobileLabel: 'Tanggal',
        mobileValue: (row: MyAssignedRoomRow) =>
          formatAssignedDate(row.startsAt),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'whitespace-nowrap tabular-nums' },
          formatAssignedDate(row.original.startsAt),
        ),
    },
    {
      id: 'time',
      header: 'Waktu',
      size: 120,
      meta: {
        align: 'center',
        mobileLabel: 'Waktu',
        mobileValue: (row: MyAssignedRoomRow) =>
          formatAssignedTime(row.startsAt, row.endsAt),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'whitespace-nowrap tabular-nums' },
          formatAssignedTime(row.original.startsAt, row.original.endsAt),
        ),
    },
    {
      id: 'registered',
      header: 'Peserta',
      size: 112,
      meta: {
        align: 'center',
        mobileLabel: 'Peserta',
        mobileValue: (row: MyAssignedRoomRow) =>
          `${row.registeredCount} / ${row.capacity}`,
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          `${row.original.registeredCount} / ${row.original.capacity}`,
        ),
    },
    {
      id: 'status',
      header: 'Status',
      size: 132,
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: MyAssignedRoomRow) => PHASE_LABEL[row.phase],
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: PHASE_VARIANT[row.original.phase] },
          () => PHASE_LABEL[row.original.phase],
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      cell: ({ row }) =>
        h(ActionCell, {
          viewLabel: 'Pantau',
          hideEdit: true,
          hideDelete: true,
          onView: () => onOpen(row.original),
        }),
    },
  ]
}
