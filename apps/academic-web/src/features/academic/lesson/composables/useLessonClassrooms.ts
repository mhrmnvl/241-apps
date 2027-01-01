import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { classroomApi } from '@/features/academic/classroom'
import { queryKeys } from '@/shared/queryKeys'
import { useAcademicPeriod } from '@/features/academic/shared/useAcademicPeriod'

export function useLessonClassrooms() {
  const { can } = useRoleGuard()
  const canRead = computed(() => can('classrooms.read'))
  const period = useAcademicPeriod()

  const query = useQuery({
    queryKey: computed(() => [
      ...queryKeys.lessonClassrooms,
      period.yearId.value,
    ]),
    queryFn: () =>
      classroomApi.list({
        isActive: true,
        academicYearId: period.yearId.value,
      }),
    enabled: computed(() => canRead.value && period.ready.value),
  })

  return {
    period,
    classrooms: computed(() => query.data.value ?? []),
    canReadClassrooms: canRead,
    isLoading: computed(() => query.isPending.value && canRead.value),
    isError: computed(() => query.isError.value || period.query.isError.value),
    isFetching: computed(
      () => query.isFetching.value || period.query.isFetching.value,
    ),
    refetch: () =>
      period.query.isError.value ? period.query.refetch() : query.refetch(),
  }
}
