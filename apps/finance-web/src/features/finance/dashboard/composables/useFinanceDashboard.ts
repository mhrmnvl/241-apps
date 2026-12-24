import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { keepPreviousData, useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { referencesService } from '../../shared/services/referencesService'
import type { DashboardQuery } from '../../shared/types'
import { dashboardService } from '../services/dashboardService'
import { queryKeys } from '@/shared/queryKeys'

export function useFinanceDashboard() {
  const { can } = useRoleGuard()

  const canViewApprovals = computed(() => can('finance-transactions.approve'))
  const canViewBudgets = computed(() => can('finance-budgets.read'))
  const canViewReports = computed(() => can('finance-reports.read'))
  const canViewAcademicYears = computed(
    () => canViewReports.value || can('finance-budgets.read'),
  )

  const dailyDate = ref(todayWib())
  const academicYearId = ref<string>('')

  const queryParams = computed<DashboardQuery>(() => ({
    months: 12,
    ...(dailyDate.value ? { date: dailyDate.value } : {}),
    ...(academicYearId.value ? { academicYearId: academicYearId.value } : {}),
  }))

  const query = useQuery({
    queryKey: queryKeys.dashboardList(queryParams),
    queryFn: () => dashboardService.getDashboard(queryParams.value),
    placeholderData: keepPreviousData,
  })

  const academicYearsQuery = useQuery({
    queryKey: queryKeys.referencesAcademicYears,
    queryFn: () => referencesService.listAcademicYears(),
    enabled: canViewAcademicYears,
  })

  const selectedAcademicYearValue = computed<string>({
    get: () => {
      if (academicYearId.value) return academicYearId.value
      return query.data.value?.resolvedAcademicYearId ?? 'ALL'
    },
    set: (value: string) => {
      academicYearId.value = value
    },
  })

  return {
    canViewApprovals,
    canViewBudgets,
    canViewReports,
    dailyDate,
    academicYearId: selectedAcademicYearValue,
    academicYears: computed(() => academicYearsQuery.data.value ?? []),
    dashboard: query.data,
    isPending: query.isPending,
    isFetching: query.isFetching,
    isError: query.isError,
    refetch: query.refetch,
  }
}
