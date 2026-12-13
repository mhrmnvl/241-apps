import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import type { LiveNote } from '../composables/useAllRoomsMonitor'
import type { RoomMonitorParticipant } from '../types'

const shortClock = new Intl.DateTimeFormat('id-ID', {
  hour: '2-digit',
  minute: '2-digit',
  hour12: false,
})

export function buildLiveNoteColumns(
  participants: RoomMonitorParticipant[],
): DataTableColumnDef<LiveNote>[] {
  const numberOf = new Map(
    participants.map((row) => [row.studentId, row.participantNumber]),
  )
  const time = (item: LiveNote) =>
    shortClock.format(new Date(item.note.recordedAt))
  const number = (item: LiveNote) => numberOf.get(item.note.studentId) ?? '-'

  return [
    {
      id: 'room',
      header: 'Ruang',
      meta: {
        align: 'center',
        mobileLabel: 'Ruang',
        mobileValue: (item: LiveNote) => item.roomName,
      },
      cell: ({ row }) => row.original.roomName,
    },
    {
      id: 'time',
      header: 'Jam',
      meta: { align: 'center', mobileLabel: 'Jam', mobileValue: time },
      cell: ({ row }) => time(row.original),
    },
    {
      id: 'number',
      header: 'No. Peserta',
      meta: {
        align: 'center',
        mobileLabel: 'No. Peserta',
        mobileValue: number,
      },
      cell: ({ row }) => number(row.original),
    },
    {
      id: 'student',
      header: 'Nama',
      meta: {
        align: 'left',
        strong: true,
        mobile: 'title',
        mobileValue: (item: LiveNote) => item.note.studentName ?? '-',
      },
      cell: ({ row }) => row.original.note.studentName ?? '-',
    },
    {
      id: 'category',
      header: 'Kategori',
      meta: {
        align: 'center',
        mobileLabel: 'Kategori',
        mobileValue: (item: LiveNote) => item.note.category,
      },
      cell: ({ row }) => row.original.note.category,
    },
    {
      id: 'note',
      header: 'Catatan',
      meta: {
        align: 'left',
        mobileLabel: 'Catatan',
        mobileValue: (item: LiveNote) => item.note.note,
      },
      cell: ({ row }) => row.original.note.note,
    },
  ]
}
