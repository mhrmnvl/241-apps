import type { TableColumn } from '@mts241alikhlash/ui'
import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { RouterLink } from 'vue-router'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  ETHICS_SEVERITY_LABELS,
  ETHICS_SEVERITY_VARIANTS,
  INCIDENT_STATUS_LABELS,
  INCIDENT_STATUS_VARIANTS,
} from '@/shared/labels'
import type { Incident, IncidentKind } from '../types'
import { renderIncidentActions } from './incidentActionCell'

export interface IncidentColumnHandlers {
  kind: IncidentKind
  canUpdate: boolean
  canDelete: boolean
  onView: (incident: Incident) => void
  onEdit: (incident: Incident) => void
  onDelete: (incident: Incident) => Promise<boolean>
  onPrintSlip: (incident: Incident) => void
}

export function createIncidentColumns(
  handlers: IncidentColumnHandlers,
): TableColumn<Incident>[] {
  const columns: TableColumn<Incident>[] = [
    {
      accessorKey: 'occurredOn',
      header: 'Tanggal',
      meta: {
        sortable: true,
        mobileLabel: 'Tanggal',
        mobileValue: (row) => formatDate(row.occurredOn),
      },
      cell: ({ row }) =>
        h('div', { class: 'flex flex-col gap-0.5 tabular-nums' }, [
          h('span', formatDate(row.original.occurredOn)),
          row.original.occurredTime
            ? h(
                'span',
                { class: 'text-xs text-muted-foreground' },
                `${formatTime(row.original.occurredTime)} WIB`,
              )
            : null,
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
      accessorKey: 'summary',
      header: handlers.kind === 'TARDINESS' ? 'Alasan Kesiangan' : 'Keterangan',
      enableSorting: false,
      meta: { mobileLabel: 'Keterangan' },
      cell: ({ row }) =>
        h('div', { class: 'flex flex-col gap-0.5' }, [
          h(
            RouterLink,
            {
              to: `/incidents/${row.original.id}`,
              class: 'line-clamp-2 font-medium text-primary hover:underline',
            },
            () => row.original.summary,
          ),
          row.original.ethicsRuleCode
            ? h(
                'span',
                { class: 'text-xs text-muted-foreground' },
                `${row.original.ethicsRuleCode} · ${row.original.ethicsRuleTitle ?? ''}`,
              )
            : null,
        ]),
    },
  ]

  if (handlers.kind === 'VIOLATION') {
    columns.push(
      {
        accessorKey: 'severity',
        header: 'Tingkat',
        meta: {
          align: 'center',
          sortable: true,
          mobileLabel: 'Tingkat',
          mobileValue: (row) => ETHICS_SEVERITY_LABELS[row.severity],
        },
        cell: ({ row }) =>
          h(
            Badge,
            { variant: ETHICS_SEVERITY_VARIANTS[row.original.severity] },
            () => ETHICS_SEVERITY_LABELS[row.original.severity],
          ),
      },
      {
        accessorKey: 'points',
        header: 'Poin',
        enableSorting: false,
        meta: { align: 'right', mobileLabel: 'Poin' },
        cell: ({ row }) =>
          h('span', { class: 'tabular-nums' }, String(row.original.points)),
      },
    )
  }

  columns.push({
    accessorKey: 'status',
    header: 'Status',
    meta: {
      align: 'center',
      sortable: true,
      mobileLabel: 'Status',
      mobileValue: (row) => INCIDENT_STATUS_LABELS[row.status],
    },
    cell: ({ row }) =>
      h(
        Badge,
        { variant: INCIDENT_STATUS_VARIANTS[row.original.status] },
        () => INCIDENT_STATUS_LABELS[row.original.status],
      ),
  })

  if (
    handlers.kind === 'TARDINESS' ||
    handlers.canUpdate ||
    handlers.canDelete
  ) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => renderIncidentActions(row.original, handlers),
    })
  }

  return columns
}
