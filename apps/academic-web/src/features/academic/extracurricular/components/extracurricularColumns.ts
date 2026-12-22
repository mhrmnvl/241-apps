import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { WEEKDAY_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import { h } from 'vue'
import { Users } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import {
  type Extracurricular,
  type ExtracurricularColumnActions,
} from '../types'

function scheduleText(item: Extracurricular): string {
  if (item.schedules.length === 0) return '-'
  return item.schedules
    .map(
      (s) =>
        `${WEEKDAY_NAMES[s.dayOfWeek % 7] ?? ''} ${s.startTime}–${s.endTime}`,
    )
    .join(', ')
}

export function createExtracurricularColumns(
  actions: ExtracurricularColumnActions,
): DataTableColumnDef<Extracurricular>[] {
  const columns: DataTableColumnDef<Extracurricular>[] = [
    {
      id: 'name',
      header: 'Ekstrakurikuler',
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) => row.original.name,
    },
    {
      id: 'supervisor',
      header: 'Pembina',
      meta: {
        align: 'left',
        mobileLabel: 'Pembina',
        mobileValue: (row: Extracurricular) =>
          actions.employeeName(row.supervisorEmployeeId),
      },
      cell: ({ row }) =>
        actions.employeeName(row.original.supervisorEmployeeId),
    },
    {
      id: 'schedule',
      header: 'Jadwal Latihan',
      meta: {
        align: 'left',
        mobileLabel: 'Jadwal',
        mobileValue: (row: Extracurricular) => scheduleText(row),
      },
      cell: ({ row }) => scheduleText(row.original),
    },
    {
      id: 'members',
      header: 'Jumlah Anggota',
      meta: {
        align: 'center',
        mobileLabel: 'Jumlah Anggota',
        mobileValue: (row: Extracurricular) => `${row.memberCount} siswa`,
      },
      cell: ({ row }) => `${row.original.memberCount} siswa`,
    },
  ]

  if (actions.canManage || actions.canManageMembers) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          editLabel: 'Ubah',
          hideEdit: !actions.canManage,
          hideDelete: !actions.canManage,
          deleteTitle: `Hapus ${row.original.name}?`,
          deleteDescription:
            'Ekstrakurikuler dan daftar anggotanya akan dihapus.',
          items: actions.canManageMembers
            ? [
                {
                  label: 'Anggota',
                  icon: Users,
                  onClick: () => actions.onOpenMembers(row.original),
                },
              ]
            : [],
          onEdit: () => actions.onEdit(row.original),
          onDelete: (callbacks: {
            closeAlert: () => void
            setLoading: (state: boolean) => void
          }) => actions.onDelete(row.original, callbacks),
        }),
    })
  }

  return columns
}
