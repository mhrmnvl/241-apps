import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { dashboardApi } from '../api/dashboardApi'
import { queryKeys } from '@/shared/queryKeys'

const FIVE_MINUTES = 5 * 60 * 1000

export function useDashboardStats() {
  const { can } = useRoleGuard()

  const canReadUsers = computed(() => can('users.read'))
  const canReadRoles = computed(() => can('roles.read'))
  const canReadAuditLogs = computed(() => can('audit-logs.read'))

  const users = useQuery({
    queryKey: queryKeys.dashboardUsers,
    queryFn: dashboardApi.getUserSummary,
    select: (summary) => summary.total,
    staleTime: FIVE_MINUTES,
    enabled: canReadUsers,
  })

  const roles = useQuery({
    queryKey: queryKeys.dashboardRoles,
    queryFn: dashboardApi.getRoleCount,
    staleTime: FIVE_MINUTES,
    enabled: canReadRoles,
  })

  const permissions = useQuery({
    queryKey: queryKeys.dashboardPermissions,
    queryFn: dashboardApi.getPermissionCount,
    staleTime: FIVE_MINUTES,
    enabled: canReadRoles,
  })

  const auditLogs = useQuery({
    queryKey: queryKeys.dashboardAuditLogs,
    queryFn: dashboardApi.getAuditLogSummary,
    select: (summary) => summary.since,
    staleTime: FIVE_MINUTES,
    enabled: canReadAuditLogs,
  })

  const hasAnyStat = computed(
    () => canReadUsers.value || canReadRoles.value || canReadAuditLogs.value,
  )

  return {
    canReadUsers,
    canReadRoles,
    canReadAuditLogs,
    hasAnyStat,
    users,
    roles,
    permissions,
    auditLogs,
  }
}
