import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { keepPreviousData, useQuery } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { referencesService } from '../../shared/services/referencesService'
import type { DashboardQuery } from '../../shared/types'
import { dashboardService } from '../services/dashboardService'

export function useFinanceDashboard() {
  const { hasPermission } = useAuthSession()

  const canViewApprovals = computed(() =>
    hasPermission('finance-transactions.approve'),
  )
  const canViewBudgets = computed(() => hasPermission('finance-budgets.read'))
  const canViewReports = computed(() => hasPermission('finance-reports.read'))
  const canViewAcademicYears = computed(
    () => canViewReports.value || hasPermission('finance-budgets.read'),
  )

  const dailyDate = ref(todayWib())
  const academicYearId = ref<string>('')

  const queryParams = computed<DashboardQuery>(() => ({
    months: 12,
    ...(dailyDate.value ? { date: dailyDate.value } : {}),
    ...(academicYearId.value ? { academicYearId: academicYearId.value } : {}),
  }))

  const query = useQuery({
    queryKey: ['finance', 'dashboard', queryParams],
    queryFn: () => dashboardService.getDashboard(queryParams.value),
    placeholderData: keepPreviousData,
  })

  const academicYearsQuery = useQuery({
    queryKey: ['finance', 'references', 'academic-years'],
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
