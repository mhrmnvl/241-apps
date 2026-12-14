import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { h } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { TimerReset } from '@lucide/vue'
import type { SeatedStudent } from '../services/examEventService'
import type { SupervisorSlot, UserOption } from '../types'
import { seatLabel } from '../types'

export const supervisorDisplayName = (
  userId: string | null,
  people: UserOption[],
): string => {
  if (userId === null) return 'Belum ditentukan'
  return people.find((person) => person.id === userId)?.identifier ?? userId
}

const windowFormat = new Intl.DateTimeFormat('id-ID', {
  day: 'numeric',
  month: 'short',
  hour: '2-digit',
  minute: '2-digit',
})

export interface SeatColumnOptions {
  canFlag: (seat: SeatedStudent) => boolean
  onFlag: (seat: SeatedStudent) => void
}

export function buildSeatColumns(
  options: SeatColumnOptions,
): DataTableColumnDef<SeatedStudent>[] {
  return [
    {
      id: 'seat',
      header: 'Kursi',
      meta: {
        align: 'center',
        mobileLabel: 'Kursi',
        mobileValue: (row: SeatedStudent) => seatLabel(row.seatNumber),
      },
      cell: ({ row }) => h('span', `${row.original.seatNumber}`),
    },
    {
      id: 'nis',
      header: 'NIS',
      meta: {
        align: 'center',
        mobileLabel: 'NIS',
        mobileValue: (row: SeatedStudent) => row.nis ?? '-',
      },
      cell: ({ row }) => h('span', row.original.nis ?? '-'),
    },
    {
      id: 'nisn',
      header: 'NISN',
      meta: {
        align: 'center',
        mobileLabel: 'NISN',
        mobileValue: (row: SeatedStudent) => row.nisn ?? '-',
      },
      cell: ({ row }) => h('span', row.original.nisn ?? '-'),
    },
    {
      id: 'name',
      header: 'Nama',
      meta: { align: 'left', strong: true, mobileLabel: 'Nama' },
      cell: ({ row }) => row.original.name ?? 'Siswa tidak ditemukan',
    },
    {
      id: 'grade',
      header: 'Tingkat',
      meta: {
        sortKind: 'grade',
        align: 'center',
        mobileLabel: 'Tingkat',
        mobileValue: (row: SeatedStudent) => gradeText(row.gradeName),
      },
      cell: ({ row }) => gradeText(row.original.gradeName),
    },
    {
      id: 'classroom',
      header: 'Kelas',
      meta: {
        sortKind: 'grade',
        align: 'center',
        mobileLabel: 'Kelas',
        mobileValue: (row: SeatedStudent) => row.className ?? '-',
      },
      cell: ({ row }) => row.original.className ?? '-',
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      cell: ({ row }) =>
        options.canFlag(row.original)
          ? h(ActionCell, {
              hideEdit: true,
              hideDelete: true,
              items: [
                {
                  label: 'Izinkan masuk terlambat',
                  icon: TimerReset,
                  onClick: () => options.onFlag(row.original),
                },
              ],
            })
          : null,
    },
  ]
}

export interface SupervisorColumnOptions {
  canSubstitute: boolean
  userName: (userId: string | null) => string
  onSubstitute: (slot: SupervisorSlot) => void
}

export function buildSupervisorColumns(
  options: SupervisorColumnOptions,
): DataTableColumnDef<SupervisorSlot>[] {
  const windowText = (slot: SupervisorSlot) =>
    `${windowFormat.format(new Date(slot.startsAt))}–${windowFormat.format(new Date(slot.endsAt))}`

  return [
    {
      id: 'window',
      header: 'Jam',
      meta: { align: 'left', strong: true },
      cell: ({ row }) => h('span', windowText(row.original)),
    },
    {
      id: 'scheduled',
      header: 'Dijadwalkan',
      meta: {
        mobileLabel: 'Dijadwalkan',
        mobileValue: (row: SupervisorSlot) =>
          options.userName(row.scheduledUserId ?? null),
      },
      cell: ({ row }) => options.userName(row.original.scheduledUserId ?? null),
    },
    {
      id: 'actual',
      header: 'Bertugas',
      meta: {
        mobileLabel: 'Bertugas',
        mobileValue: (row: SupervisorSlot) =>
          options.userName(row.actualUserId ?? null),
      },
      cell: ({ row }) => {
        const substituted =
          row.original.actualUserId !== row.original.scheduledUserId
        return substituted
          ? h('span', { class: 'flex items-center gap-2' }, [
              options.userName(row.original.actualUserId ?? null),
              h(Badge, { variant: 'outline' }, () => 'Pengganti'),
            ])
          : options.userName(row.original.actualUserId ?? null)
      },
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      cell: ({ row }) =>
        options.canSubstitute
          ? h(ActionCell, {
              editLabel: 'Ganti',
              hideDelete: true,
              onEdit: () => options.onSubstitute(row.original),
            })
          : null,
    },
  ]
}
