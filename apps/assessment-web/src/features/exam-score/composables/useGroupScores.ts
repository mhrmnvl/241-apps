import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, type Ref } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { examScoreApi } from '../api/examScoreApi'
import { examScoreQueryKeys } from '../queryKeys'
import type { ExamScoreGroup } from '../types'
import { periodKeyOf } from './scoreFilterOptions'

export function useGroupScores(group: Ref<ExamScoreGroup | null>) {
  const query = useQuery({
    queryKey: computed(() => examScoreQueryKeys.scores(group.value)),
    queryFn: () => {
      const { semesterId, classroomId, subjectId } = group.value!
      return examScoreApi.listAllScores({ semesterId, classroomId, subjectId })
    },
    enabled: computed(() => group.value !== null),
  })

  const groupScores = computed(() => {
    const selected = group.value
    if (!selected) return []
    return (query.data.value ?? []).filter(
      (row) =>
        periodKeyOf(row) === periodKeyOf(selected) &&
        row.gradeId === selected.gradeId,
    )
  })
  const scoresError = computed(() =>
    query.error.value
      ? readServiceError(query.error.value, 'Gagal memuat nilai ujian.')
      : null,
  )

  return { groupScores, scoresError, scoresLoading: query.isLoading }
}
