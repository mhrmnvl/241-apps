import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { BatteryWarning, ShieldAlert } from '@lucide/vue'
import type { RoomMonitorParticipant } from '../types'
import {
  batteryText,
  clientLabel,
  disturbanceText,
  isLowBattery,
  lastSeenText,
  readinessText,
  readinessWarnings,
  startedText,
  statusNode,
  statusText,
  submittedText,
  syncText,
} from './roomParticipantHelpers'

export function buildParticipantTelemetryColumns(): DataTableColumnDef<RoomMonitorParticipant>[] {
  return [
    {
      id: 'sync',
      header: 'Sinkronisasi',
      meta: {
        align: 'center',
        mobileLabel: 'Sinkronisasi',
        mobileValue: (row: RoomMonitorParticipant) =>
          row.session == null ? '-' : syncText(row.session),
      },
      cell: ({ row }) => {
        const session = row.original.session
        if (session == null) return '-'
        return h(
          'span',
          {
            class:
              session.unsyncedCount > 0
                ? 'whitespace-nowrap text-warning'
                : 'whitespace-nowrap',
          },
          syncText(session),
        )
      },
    },
    {
      id: 'disturbance',
      header: 'Gangguan',
      meta: {
        align: 'center',
        mobileLabel: 'Gangguan',
        mobileValue: disturbanceText,
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'whitespace-nowrap' },
          disturbanceText(row.original),
        ),
    },
    {
      id: 'startedAt',
      header: 'Mulai',
      meta: {
        align: 'center',
        mobileLabel: 'Mulai',
        mobileValue: (row: RoomMonitorParticipant) => startedText(row.session),
      },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, startedText(row.original.session)),
    },
    {
      id: 'lastSeenAt',
      header: 'Terakhir Aktif',
      meta: {
        align: 'center',
        mobileLabel: 'Terakhir Aktif',
        mobileValue: (row: RoomMonitorParticipant) => lastSeenText(row.session),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          lastSeenText(row.original.session),
        ),
    },
    {
      id: 'submittedAt',
      header: 'Selesai',
      meta: {
        align: 'center',
        mobileLabel: 'Selesai',
        mobileValue: (row: RoomMonitorParticipant) =>
          submittedText(row.session),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          submittedText(row.original.session),
        ),
    },
    {
      id: 'battery',
      header: 'Baterai',
      meta: {
        align: 'center',
        mobileLabel: 'Baterai',
        mobileValue: (row: RoomMonitorParticipant) =>
          row.session == null ? '-' : batteryText(row.session),
      },
      cell: ({ row }) => {
        const session = row.original.session
        if (session == null) return '-'
        return h(
          'span',
          {
            class: isLowBattery(session)
              ? 'flex items-center justify-center gap-1 whitespace-nowrap font-medium text-destructive'
              : 'flex items-center justify-center gap-1 whitespace-nowrap text-muted-foreground',
          },
          [
            isLowBattery(session)
              ? h(BatteryWarning, { class: 'size-3.5' })
              : null,
            h('span', batteryText(session)),
          ],
        )
      },
    },
    {
      id: 'client',
      header: 'Aplikasi',
      meta: {
        mobile: 'hide',
        align: 'center',
        mobileLabel: 'Aplikasi',
        mobileValue: (row: RoomMonitorParticipant) => clientLabel(row.session),
      },
      cell: ({ row }) => clientLabel(row.original.session),
    },
    {
      id: 'readiness',
      header: 'Perangkat',
      meta: {
        mobile: 'hide',
        align: 'center',
        mobileLabel: 'Perangkat',
        mobileValue: (row: RoomMonitorParticipant) =>
          readinessText(row.session),
      },
      cell: ({ row }) => {
        const session = row.original.session
        if (session == null) return '-'
        const warnings = readinessWarnings(session)
        return h(
          'span',
          {
            class:
              warnings.length > 0
                ? 'flex items-center justify-center gap-1 whitespace-nowrap font-medium text-destructive'
                : 'flex items-center justify-center gap-1 whitespace-nowrap text-muted-foreground',
          },
          [
            warnings.length > 0 ? h(ShieldAlert, { class: 'size-3.5' }) : null,
            h('span', readinessText(session)),
          ],
        )
      },
    },
    {
      id: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: statusText,
      },
      cell: ({ row }) => statusNode(row.original),
    },
  ]
}
