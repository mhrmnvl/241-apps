import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { dashboardService } from '../services/dashboardService'

export function useLibraryDashboard() {
  const query = useQuery({
    queryKey: ['library', 'dashboard'],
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
