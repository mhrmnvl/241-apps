import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { dashboardService } from '../services/dashboardService'
import { queryKeys } from '@/shared/queryKeys'

export function useLibraryDashboard() {
  const query = useQuery({
    queryKey: queryKeys.dashboard,
    queryFn: () => dashboardService.getSummary(),
  })

  return {
    dashboard: computed(() => query.data.value ?? null),
    topTitles: computed(() => query.data.value?.topBorrowedTitles ?? []),
    isPending: query.isPending,
    isError: query.isError,
    refetch: query.refetch,
  }
}
