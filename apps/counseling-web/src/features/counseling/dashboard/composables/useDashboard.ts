import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import {
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { useSemestersQuery } from '@/features/counseling/references/composables/useCounselingReferences'
import { dashboardService } from '../services/dashboardService'
import { queryKeys } from '@/shared/queryKeys'

export function useDashboard() {
  const semesterId = useQueryState('semesterId', queryString('ALL'))
  const selectedSemesterId = computed(() =>
    semesterId.value === 'ALL' ? undefined : semesterId.value,
  )

  const semestersQuery = useSemestersQuery()
  const summaryQuery = useQuery({
    queryKey: queryKeys.dashboardBySemesterId(selectedSemesterId),
    queryFn: () => dashboardService.getSummary(selectedSemesterId.value),
  })

  return {
    semesterId,
    semesters: computed(() => semestersQuery.data.value ?? []),
    summary: computed(() => summaryQuery.data.value ?? null),
    attentionStudents: computed(
      () => summaryQuery.data.value?.attentionStudents ?? [],
    ),
    recentActivities: computed(
      () => summaryQuery.data.value?.recentActivities ?? [],
    ),
    isPending: summaryQuery.isPending,
    isError: summaryQuery.isError,
    refetch: summaryQuery.refetch,
  }
}
