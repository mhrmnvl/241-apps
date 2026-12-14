import { computed, type Ref } from 'vue'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { assessmentErrorMessage } from '@/shared/api/errorMessage'
import { examScoreApi } from '../api/examScoreApi'
import { examScoreQueryKeys } from '../queryKeys'

export interface ScoreFilters {
  semesterId: Ref<string>
}

export function useScoreList(filters: ScoreFilters) {
  const queryClient = useQueryClient()

  const query = useQuery({
    queryKey: computed(() =>
      examScoreQueryKeys.scores(filters.semesterId.value),
    ),
    queryFn: () => {
      const semesterId = filters.semesterId.value.trim()
      return examScoreApi.listAllScores(semesterId ? { semesterId } : {})
    },
    placeholderData: (previous) => previous,
  })

  const scores = computed(() => query.data.value ?? [])
  const listError = computed(() =>
    query.error.value
      ? assessmentErrorMessage(query.error.value, 'Gagal memuat nilai ujian.')
      : null,
  )

  function refresh() {
    return queryClient.invalidateQueries({ queryKey: examScoreQueryKeys.all })
  }

  return {
    scores,
    listError,
    loading: query.isPending,
    refresh,
  }
}
