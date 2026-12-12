import type { components } from '@mts241alikhlash/admission-api'

export type PaymentQueueStatus = components['schemas']['PaymentQueueStatus']
export type PaymentQueueRowDto = components['schemas']['PaymentQueueRowDto']
export type PaymentQueueMetaDto = components['schemas']['PaymentQueueMetaDto']
export type PaymentDecisionDto = components['schemas']['PaymentDecisionDto']
export type EligibleApplicationDto =
  components['schemas']['EligibleApplicationDto']

export interface PaymentQueueQuery {
  status?: PaymentQueueStatus
  search?: string
  waveId?: string
  page?: number
  limit?: number
}

export interface StaffPaymentPayload {
  applicationId: string
  bankAccountId: string
  bankName: string
  senderAccountName: string
  transferDate: string
}
