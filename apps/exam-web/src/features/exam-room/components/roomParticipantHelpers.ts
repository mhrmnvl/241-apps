import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { RoomMonitorParticipant, RoomMonitorSession } from '../types'
import { eventLabel, reasonLabel } from '../types'

const timeFormat = new Intl.DateTimeFormat('id-ID', {
  hour: '2-digit',
  minute: '2-digit',
})

const LOW_BATTERY = 15

export const syncText = (session: RoomMonitorSession): string =>
  session.unsyncedCount > 0
    ? `${session.syncedAnswerCount} terkirim • ${session.unsyncedCount} tertunda di HP`
    : `${session.syncedAnswerCount} terkirim`

export const progressText = (row: RoomMonitorParticipant) =>
  row.offline
    ? '-'
    : row.session == null
      ? `0 / ${row.totalQuestions} soal`
      : `${row.session.answeredCount} / ${row.totalQuestions} soal`

export const isLowBattery = (session: RoomMonitorSession): boolean =>
  session.batteryLevel != null &&
  session.batteryLevel < LOW_BATTERY &&
  session.isCharging !== true

export const batteryText = (session: RoomMonitorSession): string => {
  if (session.batteryLevel == null) return '-'
  const charging = session.isCharging === true ? ' (dicas)' : ''
  return `${session.batteryLevel}%${charging}`
}

type ReadinessFlag = 'dndGranted' | 'lockTaskActive' | 'batteryUnrestricted'

const READINESS_LABELS = [
  ['dndGranted', 'DND'],
  ['lockTaskActive', 'pinning layar'],
  ['batteryUnrestricted', 'optimisasi baterai'],
] as const satisfies readonly [ReadinessFlag, string][]

export const readinessWarnings = (session: RoomMonitorSession): string[] =>
  READINESS_LABELS.filter(([flag]) => session[flag] !== true).map(
    ([, label]) => label,
  )

export const readinessText = (
  session: RoomMonitorSession | null | undefined,
): string => {
  if (session == null) return '-'
  const warnings = readinessWarnings(session)
  return warnings.length === 0 ? 'Siap' : `Belum siap: ${warnings.join(' · ')}`
}

const clockText = (iso: string | null | undefined): string =>
  iso == null ? '-' : timeFormat.format(new Date(iso))

export const startedText = (
  session: RoomMonitorSession | null | undefined,
): string => (session == null ? '-' : clockText(session.startedAt))

export const lastSeenText = (
  session: RoomMonitorSession | null | undefined,
): string => (session == null ? '-' : clockText(session.lastSeenAt))

export const submittedText = (
  session: RoomMonitorSession | null | undefined,
): string => (session == null ? '-' : clockText(session.submittedAt))

export const disturbanceText = (row: RoomMonitorParticipant): string => {
  const session = row.session
  if (session == null) return '-'
  const parts: string[] = []
  if (session.violationCount > 0) parts.push(`${session.violationCount}×`)
  if (session.lastEvent != null) {
    parts.push(
      `${eventLabel(session.lastEvent.type)} ${timeFormat.format(new Date(session.lastEvent.occurredAt))}`,
    )
  }
  return parts.length === 0 ? '-' : parts.join(' · ')
}

export const statusNode = (row: RoomMonitorParticipant) => {
  const absence = row.absence
  if (absence != null) {
    return h(
      Badge,
      { variant: 'destructive' },
      () => `Tidak Hadir: ${reasonLabel(absence.reason)}`,
    )
  }
  const session = row.session
  if (session == null) {
    return h(Badge, { variant: 'outline' }, () =>
      row.offline ? 'Offline' : 'Belum Mulai',
    )
  }
  if (session.lockedByViolation) {
    return h(Badge, { variant: 'destructive' }, () => 'Terkunci Pelanggaran')
  }
  if (session.requiresTokenReentry) {
    return h(Badge, { variant: 'secondary' }, () => 'Menunggu Token Ulang')
  }
  if (session.status === 'IN_PROGRESS') {
    return h(Badge, { variant: 'default' }, () => 'Mengerjakan')
  }
  return h(Badge, { variant: 'outline' }, () => 'Terkumpul')
}

export const statusText = (row: RoomMonitorParticipant): string => {
  const absence = row.absence
  if (absence != null) {
    return `Tidak Hadir: ${reasonLabel(absence.reason)}`
  }
  const session = row.session
  if (session == null) return row.offline ? 'Offline' : 'Belum Mulai'
  if (session.lockedByViolation) return 'Terkunci Pelanggaran'
  if (session.requiresTokenReentry) return 'Menunggu Token Ulang'
  return session.status === 'IN_PROGRESS' ? 'Mengerjakan' : 'Terkumpul'
}

export function clientLabel(
  session: RoomMonitorSession | null | undefined,
): string {
  if (session == null) return '-'
  return session.client === 'SEB' ? 'Safe Exam Browser' : 'Istiqra'
}
