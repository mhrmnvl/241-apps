import { identityClient, unwrap } from '@/shared/api/clients'
import type { AuditLogSummary, UserSummary } from '../types'

export const dashboardApi = {
  getUserSummary: (): Promise<UserSummary> =>
    unwrap(identityClient.GET('/users/summary')),

  getAuditLogSummary: (): Promise<AuditLogSummary> =>
    unwrap(identityClient.GET('/audit-logs/summary')),

  getRoleCount: async (): Promise<number> => {
    const roles = await unwrap(identityClient.GET('/roles'))
    return roles.length
  },

  getPermissionCount: async (): Promise<number> => {
    const permissions = await unwrap(identityClient.GET('/permissions'))
    return permissions.length
  },
}
