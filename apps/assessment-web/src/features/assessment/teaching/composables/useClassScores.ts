import { computed, type Ref } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { finalScoreApi } from '@/features/assessment/final-score'
import type { TeachingAssignment } from '@/features/lookup/teaching-assignment'
import { teachingQueryKeys } from '../queryKeys'

export function useClassScores(assignment: Ref<TeachingAssignment>) {
  const { can } = useRoleGuard()

  const finalScoreQuery = useQuery({
    queryKey: computed(() =>
      teachingQueryKeys.finalScore(
        assignment.value.classroomId,
        assignment.value.subjectId,
        assignment.value.semesterId,
      ),
    ),
    queryFn: () =>
      finalScoreApi.getSubject(
        assignment.value.classroomId,
        assignment.value.subjectId,
        assignment.value.semesterId,
      ),
    enabled: computed(() => can('student-scores.read')),
  })

  const scoresError = computed(() =>
    finalScoreQuery.isLoadingError.value
      ? readServiceError(
          finalScoreQuery.error.value,
          'Terjadi kesalahan saat mengambil nilai kelas ini.',
        )
      : null,
  )

  return { finalScoreQuery, scoresError }
}
