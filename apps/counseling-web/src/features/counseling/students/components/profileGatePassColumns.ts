import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { formatCounselingDate, formatTimeHm } from '@/shared/format'
import {
  GATE_PASS_DIRECTION_LABELS,
  GATE_PASS_REASON_LABELS,
  GATE_PASS_STATUS_LABELS,
  GATE_PASS_STATUS_VARIANTS,
} from '@/shared/labels'
import type { TableColumn } from '@/shared/table'
import type { StudentProfileGatePass } from '../types'

export function createProfileGatePassColumns(): TableColumn<StudentProfileGatePass>[] {
  return [
    {
      accessorKey: 'passNumber',
      header: 'No. Izin',
      meta: { mobileLabel: 'No. Izin' },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.passNumber),
    },
    {
      accessorKey: 'passDate',
      header: 'Tanggal',
      meta: {
        mobileLabel: 'Tanggal',
        mobileValue: (row) => formatCounselingDate(row.passDate),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          formatCounselingDate(row.original.passDate),
        ),
    },
    {
      accessorKey: 'direction',
      header: 'Jenis Izin',
      meta: {
        mobileLabel: 'Jenis Izin',
        mobileValue: (row) => GATE_PASS_DIRECTION_LABELS[row.direction],
      },
      cell: ({ row }) => GATE_PASS_DIRECTION_LABELS[row.original.direction],
    },
    {
      accessorKey: 'reason',
      header: 'Keperluan',
      meta: { strong: true, mobile: 'title' },
      cell: ({ row }) =>
        h('div', { class: 'flex flex-col gap-0.5' }, [
          h('span', { class: 'font-medium' }, row.original.reason),
          h(
            'span',
            { class: 'text-xs text-muted-foreground' },
            GATE_PASS_REASON_LABELS[row.original.reasonCategory],
          ),
        ]),
    },
    {
      id: 'timeRange',
      header: 'Waktu',
      meta: {
        mobileLabel: 'Waktu',
        mobileValue: (row) =>
          `${formatTimeHm(row.departureTime)} - ${formatTimeHm(row.actualReturnTime ?? row.expectedReturnTime)}`,
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          `${formatTimeHm(row.original.departureTime)} - ${formatTimeHm(row.original.actualReturnTime ?? row.original.expectedReturnTime)}`,
        ),
    },
    {
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row) => GATE_PASS_STATUS_LABELS[row.status],
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: GATE_PASS_STATUS_VARIANTS[row.original.status] },
          () => GATE_PASS_STATUS_LABELS[row.original.status],
        ),
    },
  ]
}
