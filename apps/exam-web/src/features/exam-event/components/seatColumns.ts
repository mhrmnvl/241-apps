import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { h } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { TimerReset } from '@lucide/vue'
import type { SeatedStudent } from '../services/examEventService'
import type { UserOption } from '../types'
import { seatLabel } from '../types'

export const supervisorDisplayName = (
  userId: string | null,
  people: UserOption[],
): string => {
  if (userId === null) return 'Belum ditentukan'
  return people.find((person) => person.id === userId)?.username ?? userId
}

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
