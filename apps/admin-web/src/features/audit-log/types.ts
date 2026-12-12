import type { components } from '@mts241alikhlash/identity-api'

export type AuditLog = components['schemas']['AuditLogEntryResponseDto']

export interface AuditLogQueryParams {
  page?: number
  limit?: number
  search?: string
  userId?: string
  action?: string
  resource?: string
}
