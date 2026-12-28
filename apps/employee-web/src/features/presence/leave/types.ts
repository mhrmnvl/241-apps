import type { BadgeVariant } from '@mts241alikhlash/ui/badge'
import type { components } from '@mts241alikhlash/presence-api'

export type LeaveRequest = components['schemas']['LeaveRequestDto']
export type LeaveRequestStatus = components['schemas']['LeaveRequestStatus']
export type LeaveBalance = components['schemas']['LeaveBalanceDto']
export type CreateLeaveRequestInput =
  components['schemas']['CreateLeaveRequestInput']

export const STATUS_LABEL: Record<LeaveRequestStatus, string> = {
  PENDING: 'Menunggu',
  APPROVED: 'Disetujui',
  REJECTED: 'Ditolak',
  WITHDRAWN: 'Ditarik',
}

export const STATUS_VARIANT: Record<LeaveRequestStatus, BadgeVariant> = {
  PENDING: 'warning',
  APPROVED: 'success',
  REJECTED: 'destructive',
  WITHDRAWN: 'secondary',
}
