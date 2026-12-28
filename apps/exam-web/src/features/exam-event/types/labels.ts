import type { BadgeVariant } from '@mts241alikhlash/ui/badge'
import type { ExamEventStatus } from './event'

const EVENT_STATUS_LABELS: Record<ExamEventStatus, string> = {
  DRAFT: 'Draf',
  ACTIVE: 'Berlangsung',
  COMPLETED: 'Selesai',
}

export const eventStatusLabel = (status: ExamEventStatus): string =>
  EVENT_STATUS_LABELS[status]

const EVENT_STATUS_VARIANTS: Record<ExamEventStatus, BadgeVariant> = {
  DRAFT: 'secondary',
  ACTIVE: 'warning',
  COMPLETED: 'success',
}

export const eventStatusVariant = (status: ExamEventStatus) =>
  EVENT_STATUS_VARIANTS[status]

export const seatLabel = (seatNumber: number): string => `Kursi ${seatNumber}`
