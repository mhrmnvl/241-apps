import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { dashboardApi } from '../api/dashboardApi'

const FIVE_MINUTES = 5 * 60 * 1000

export function useDashboardStats() {
  const { can } = useRoleGuard()

  const canReadUsers = computed(() => can('users.read'))
  const canReadRoles = computed(() => can('roles.read'))
  const canReadAuditLogs = computed(() => can('audit-logs.read'))

  const users = useQuery({
    queryKey: ['dashboard', 'users'],
    queryFn: dashboardApi.getUserSummary,
    select: (summary) => summary.total,
    staleTime: FIVE_MINUTES,
    enabled: canReadUsers,
  })

  const roles = useQuery({
    queryKey: ['dashboard', 'roles'],
    queryFn: dashboardApi.getRoleCount,
    staleTime: FIVE_MINUTES,
    enabled: canReadRoles,
  })

  const permissions = useQuery({
    queryKey: ['dashboard', 'permissions'],
    queryFn: dashboardApi.getPermissionCount,
    staleTime: FIVE_MINUTES,
    enabled: canReadRoles,
  })

  const auditLogs = useQuery({
    queryKey: ['dashboard', 'audit-logs'],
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
