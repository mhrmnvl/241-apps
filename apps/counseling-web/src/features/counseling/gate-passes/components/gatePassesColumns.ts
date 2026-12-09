import { h } from 'vue'
import { RouterLink } from 'vue-router'
import { Badge } from '@mts241alikhlash/ui/badge'
import { formatCounselingDate, formatTimeHm } from '@/shared/format'
import {
  GATE_PASS_DIRECTION_LABELS,
  GATE_PASS_REASON_LABELS,
  GATE_PASS_STATUS_LABELS,
  GATE_PASS_STATUS_VARIANTS,
} from '@/shared/labels'
import type { TableColumn } from '@/shared/table'
import type { GatePass } from '../types'
import {
  renderGatePassActions,
  type GatePassActionHandlers,
} from './gatePassActionCell'

function formatTimeRange(row: GatePass): string {
  const out = formatTimeHm(row.departureTime)
  if (row.actualReturnTime) {
    return `${out} → ${formatTimeHm(row.actualReturnTime)} WIB`
  }
  if (row.expectedReturnTime) {
    return `${out} (est. ${formatTimeHm(row.expectedReturnTime)} WIB)`
  }
  return `${out} WIB`
}

export function createGatePassesColumns(
  handlers: GatePassActionHandlers,
): TableColumn<GatePass>[] {
  return [
    {
      accessorKey: 'passNumber',
      header: 'No. Izin',
      enableSorting: false,
      meta: { mobileLabel: 'No. Izin' },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium tabular-nums' },
          row.original.passNumber,
        ),
    },
    {
      accessorKey: 'passDate',
      header: 'Tanggal & Jam',
      meta: {
        sortable: true,
        mobileLabel: 'Tanggal & Jam',
        mobileValue: (row) =>
          `${formatCounselingDate(row.passDate)} · ${formatTimeRange(row)}`,
      },
      cell: ({ row }) =>
        h('div', { class: 'flex flex-col gap-0.5 tabular-nums' }, [
          h('span', formatCounselingDate(row.original.passDate)),
          h(
            'span',
            { class: 'text-xs text-muted-foreground' },
            formatTimeRange(row.original),
          ),
        ]),
    },
    {
      accessorKey: 'studentNameSnapshot',
      header: 'Santri',
      enableSorting: false,
      meta: { strong: true, mobile: 'title' },
      cell: ({ row }) =>
        h('div', { class: 'flex flex-col gap-0.5' }, [
          h(
            RouterLink,
            {
              to: `/students/${row.original.studentId}`,
              class: 'font-medium text-primary hover:underline',
            },
            () => row.original.studentNameSnapshot,
          ),
          h(
            'span',
            { class: 'text-xs text-muted-foreground tabular-nums' },
            [
              row.original.studentNisSnapshot
                ? `NIS ${row.original.studentNisSnapshot}`
                : null,
              row.original.classroomNameSnapshot,
            ]
              .filter(Boolean)
              .join(' · ') || '-',
          ),
        ]),
    },
    {
      accessorKey: 'direction',
      header: 'Jenis & Kategori',
      enableSorting: false,
      meta: { mobileLabel: 'Jenis & Kategori' },
      cell: ({ row }) =>
        h('div', { class: 'flex flex-col gap-0.5' }, [
          h(
            'span',
            { class: 'font-medium' },
            GATE_PASS_DIRECTION_LABELS[row.original.direction],
          ),
          h(
            'span',
            { class: 'text-xs text-muted-foreground' },
            GATE_PASS_REASON_LABELS[row.original.reasonCategory],
          ),
        ]),
    },
    {
      accessorKey: 'reason',
      header: 'Keperluan & Penjemput',
      enableSorting: false,
      meta: { mobileLabel: 'Keperluan' },
      cell: ({ row }) =>
        h('div', { class: 'flex flex-col gap-0.5' }, [
          h('span', { class: 'line-clamp-2' }, row.original.reason),
          row.original.pickupPersonName
            ? h(
                'span',
                { class: 'text-xs text-muted-foreground' },
                [
                  row.original.pickupPersonName,
                  row.original.pickupPersonRelation
                    ? `(${row.original.pickupPersonRelation})`
                    : null,
                ]
                  .filter(Boolean)
                  .join(' '),
              )
            : null,
        ]),
    },
    {
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        sortable: true,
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
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => renderGatePassActions(row.original, handlers),
    },
  ]
}
