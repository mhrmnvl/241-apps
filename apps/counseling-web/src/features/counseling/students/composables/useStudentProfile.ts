import { computed, toValue } from 'vue'
import type { MaybeRefOrGetter } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import {
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { useSemestersQuery } from '@/features/counseling/references/composables/useCounselingReferences'
import { studentProfileService } from '../services/studentProfileService'
import { queryKeys } from '@/shared/queryKeys'

export function useStudentProfile(
  studentId: MaybeRefOrGetter<string | null | undefined>,
) {
  const semesterId = useQueryState('semesterId', queryString('ALL'))
  const selectedSemesterId = computed(() =>
    semesterId.value === 'ALL' ? undefined : semesterId.value,
  )
  const resolvedStudentId = computed(() => toValue(studentId)?.trim() ?? '')

  const semestersQuery = useSemestersQuery()
  const profileQuery = useQuery({
    queryKey: queryKeys.studentProfile(resolvedStudentId, selectedSemesterId),
    queryFn: () =>
      studentProfileService.getProfile(
        resolvedStudentId.value,
        selectedSemesterId.value,
      ),
    enabled: computed(() => resolvedStudentId.value.length > 0),
  })

  return {
    semesterId,
    semesters: computed(() => semestersQuery.data.value ?? []),
    profile: computed(() => profileQuery.data.value ?? null),
    isPending: profileQuery.isPending,
    isError: profileQuery.isError,
    refetch: profileQuery.refetch,
  }
}
