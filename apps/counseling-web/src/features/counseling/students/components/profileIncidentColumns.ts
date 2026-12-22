import type { TableColumn } from '@mts241alikhlash/ui'
import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  ETHICS_SEVERITY_LABELS,
  ETHICS_SEVERITY_VARIANTS,
  INCIDENT_KIND_LABELS,
  INCIDENT_KIND_VARIANTS,
  INCIDENT_STATUS_LABELS,
  INCIDENT_STATUS_VARIANTS,
} from '@/shared/labels'
import type { StudentProfileIncident } from '../types'

export function createProfileIncidentColumns(): TableColumn<StudentProfileIncident>[] {
  return [
    {
      accessorKey: 'occurredOn',
      header: 'Tanggal',
      meta: {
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
                formatTime(row.original.occurredTime),
              )
            : null,
        ]),
    },
    {
      accessorKey: 'kind',
      header: 'Jenis',
      meta: {
        align: 'center',
        mobileLabel: 'Jenis',
        mobileValue: (row) => INCIDENT_KIND_LABELS[row.kind],
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: INCIDENT_KIND_VARIANTS[row.original.kind] },
          () => INCIDENT_KIND_LABELS[row.original.kind],
        ),
    },
    {
      accessorKey: 'summary',
      header: 'Keterangan',
      meta: { strong: true, mobile: 'title' },
      cell: ({ row }) =>
        h('div', { class: 'flex flex-col gap-0.5' }, [
          h('span', { class: 'font-medium' }, row.original.summary),
          row.original.ethicsRuleCode
            ? h(
                'span',
                { class: 'text-xs text-muted-foreground' },
                `${row.original.ethicsRuleCode} · ${row.original.ethicsRuleTitle ?? ''}`,
              )
            : null,
        ]),
    },
    {
      accessorKey: 'severity',
      header: 'Tingkat',
      meta: {
        align: 'center',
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
      meta: { align: 'right', mobileLabel: 'Poin' },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, String(row.original.points)),
    },
    {
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row) => INCIDENT_STATUS_LABELS[row.status],
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: INCIDENT_STATUS_VARIANTS[row.original.status] },
          () => INCIDENT_STATUS_LABELS[row.original.status],
        ),
    },
  ]
}
