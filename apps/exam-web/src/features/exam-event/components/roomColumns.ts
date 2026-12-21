import { h } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { ExamRoom } from '../types'

export interface RoomColumnOptions {
  canManage: boolean
  technicianName: (userId: string | null) => string
  onEdit: (room: ExamRoom) => void
}

export function buildRoomColumns(
  options: RoomColumnOptions,
): DataTableColumnDef<ExamRoom>[] {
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
      id: 'code',
      header: 'Kode',
      size: 96,
      meta: {
        align: 'center',
        strong: true,
        mobileLabel: 'Kode',
        mobileValue: (row: ExamRoom) => row.code,
      },
      cell: ({ row }) => h('span', row.original.code),
    },
    {
      id: 'name',
      header: 'Ruangan',
      meta: {
        align: 'left',
        mobile: 'title',
        mobileLabel: 'Ruangan',
        mobileValue: (row: ExamRoom) => row.name,
      },
      cell: ({ row }) => row.original.name,
    },
    {
      id: 'building',
      header: 'Gedung',
      meta: {
        align: 'left',
        mobileLabel: 'Gedung',
        mobileValue: (row: ExamRoom) => row.building ?? '-',
      },
      cell: ({ row }) => row.original.building ?? '-',
    },
    {
      id: 'capacity',
      header: 'Kapasitas',
      size: 112,
      meta: {
        align: 'center',
        mobileLabel: 'Kapasitas',
        mobileValue: (row: ExamRoom) => `${row.capacity} kursi`,
      },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, `${row.original.capacity} kursi`),
    },
    {
      id: 'technician',
      header: 'Teknisi',
      meta: {
        align: 'left',
        mobileLabel: 'Teknisi',
        mobileValue: (row: ExamRoom) =>
          options.technicianName(row.technicianUserId ?? null),
      },
      cell: ({ row }) =>
        row.original.technicianUserId
          ? options.technicianName(row.original.technicianUserId)
          : h(Badge, { variant: 'outline' }, () => 'Belum ditugaskan'),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      cell: ({ row }) =>
        h(ActionCell, {
          editLabel: 'Ubah',
          hideEdit: !options.canManage,
          hideDelete: true,
          items: [],
          onEdit: () => options.onEdit(row.original),
        }),
    },
  ]
}
