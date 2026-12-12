import { identityClient, unwrapPage } from '@/shared/api/clients'
import type { AuditLogQueryParams } from '../types'

function buildQuery(params?: AuditLogQueryParams) {
  const query: {
    page?: number
    limit?: number
    search?: string
    userId?: string
    action?: string
    resource?: string
  } = {}

  if (params?.page !== undefined) query.page = params.page
  if (params?.limit !== undefined) query.limit = params.limit
  if (params?.search) query.search = params.search
  if (params?.userId) query.userId = params.userId
  if (params?.action) query.action = params.action
  if (params?.resource) query.resource = params.resource

  return query
}

export const auditLogsApi = {
  list(params?: AuditLogQueryParams) {
    return unwrapPage(
      identityClient.GET('/audit-logs', {
        params: { query: buildQuery(params) },
      }),
    )
  },
}
