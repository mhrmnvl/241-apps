import { ATTENDANCE_STATUS_LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import type { components } from '@mts241alikhlash/presence-api'

export type PresenceDayStatus = components['schemas']['PresenceDayStatus']

export const DAY_STATUSES: readonly PresenceDayStatus[] = [
  'PRESENT',
  'LATE',
  'ABSENT',
  'ON_LEAVE',
  'OFFICIAL_DUTY',
  'NOT_EXPECTED',
]

export const DAY_STATUS_LABEL: Record<PresenceDayStatus, string> = {
  PRESENT: ATTENDANCE_STATUS_LABELS.PRESENT,
  LATE: ATTENDANCE_STATUS_LABELS.LATE,
  ABSENT: ATTENDANCE_STATUS_LABELS.ABSENT,
  ON_LEAVE: 'Izin/Cuti',
  OFFICIAL_DUTY: 'Dinas Luar',
  NOT_EXPECTED: 'Bukan hari kerja',
}
