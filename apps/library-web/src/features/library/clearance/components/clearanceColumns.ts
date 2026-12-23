import type { TableColumn } from '@mts241alikhlash/ui'
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  CLEARANCE_STATUS_LABELS,
  CLEARANCE_STATUS_VARIANTS,
} from '@/shared/labels'
import type { ClassroomStudentClearance } from '../types'

export function createClearanceColumns(): TableColumn<ClassroomStudentClearance>[] {
  return [
    {
      accessorKey: 'nis',
      header: 'NIS',
      meta: {
        mobileLabel: 'NIS',
        mobileValue: (row) => row.nis ?? '-',
      },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.nis ?? '-'),
    },
    {
      accessorKey: 'name',
      header: 'Nama Santri',
      meta: {
        strong: true,
        mobile: 'title',
        mobileValue: (row) => row.name ?? '-',
      },
      cell: ({ row }) => row.original.name ?? '-',
    },
    {
      accessorKey: 'activeLoanCount',
      header: 'Pinjaman Aktif',
      meta: {
        align: 'right',
        mobileLabel: 'Pinjaman Aktif',
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          String(row.original.activeLoanCount),
        ),
    },
    {
      accessorKey: 'overdueLoanCount',
      header: 'Terlambat',
      meta: {
        align: 'right',
        mobileLabel: 'Terlambat',
      },
      cell: ({ row }) =>
        h(
          'span',
          {
            class:
              row.original.overdueLoanCount > 0
                ? 'text-destructive tabular-nums'
                : 'tabular-nums',
          },
          String(row.original.overdueLoanCount),
        ),
    },
    {
      accessorKey: 'unpaidFineTotalRupiah',
      header: 'Denda Belum Lunas',
      meta: {
        align: 'right',
        mobileLabel: 'Denda',
        mobileValue: (row) => formatRupiah(row.unpaidFineTotalRupiah),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          formatRupiah(row.original.unpaidFineTotalRupiah),
        ),
    },
    {
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row) => CLEARANCE_STATUS_LABELS[row.status],
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: CLEARANCE_STATUS_VARIANTS[row.original.status] },
          () => CLEARANCE_STATUS_LABELS[row.original.status],
        ),
    },
  ]
}
