import type { BadgeVariant } from '@mts241alikhlash/ui/badge'
import type { PresenceDayStatus } from './types'

export { DAY_STATUS_LABEL, DAY_STATUSES } from '@/shared/presenceLabels'

export const DAY_STATUS_VARIANTS: Record<PresenceDayStatus, BadgeVariant> = {
  PRESENT: 'success',
  LATE: 'warning',
  ABSENT: 'destructive',
  ON_LEAVE: 'info',
  OFFICIAL_DUTY: 'info',
  NOT_EXPECTED: 'secondary',
}

export const TIME_LABELS = {
  checkInAt: 'Jam Masuk (WIB)',
  checkOutAt: 'Jam Pulang (WIB)',
}
