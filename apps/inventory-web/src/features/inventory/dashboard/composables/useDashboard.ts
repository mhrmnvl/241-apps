import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { dashboardApi } from '../api/dashboardApi'

export const DASHBOARD_QUERY_KEYS = {
  assets: ['inventory', 'dashboard', 'assets'] as const,
  loans: ['inventory', 'dashboard', 'loans'] as const,
  pendingApprovals: ['inventory', 'approvals', 'pending'] as const,
}

export function useDashboard() {
  const { can } = useRoleGuard()

  const canViewAssets = computed(() => can('inventory-assets.read'))
  const canViewLoans = computed(() => can('inventory-loans.read'))
  const canViewApprovals = computed(() => can('inventory-approvals.read'))
  const hasAnyCard = computed(
    () =>
      canViewAssets.value || canViewLoans.value || canViewApprovals.value,
  )

  const assetsQuery = useQuery({
    queryKey: DASHBOARD_QUERY_KEYS.assets,
    queryFn: () => dashboardApi.getAssetSummary(),
    enabled: canViewAssets,
  })

  const loansQuery = useQuery({
    queryKey: DASHBOARD_QUERY_KEYS.loans,
    queryFn: () => dashboardApi.getLoanSummary(),
    enabled: canViewLoans,
  })

  const approvalsQuery = useQuery({
    queryKey: DASHBOARD_QUERY_KEYS.pendingApprovals,
    queryFn: () => dashboardApi.getPendingApprovals(),
    enabled: canViewApprovals,
  })

  const pendingApprovalsCount = computed(
    () => approvalsQuery.data.value?.length,
  )

  return {
    canViewAssets,
    canViewLoans,
    canViewApprovals,
    hasAnyCard,
    assetsQuery,
    loansQuery,
    approvalsQuery,
    pendingApprovalsCount,
  }
}
