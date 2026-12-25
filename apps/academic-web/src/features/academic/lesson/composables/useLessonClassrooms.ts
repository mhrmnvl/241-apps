import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { classroomApi } from '@/features/academic/classroom'

export function useLessonClassrooms() {
  const { can } = useRoleGuard()
  const canRead = computed(() => can('classrooms.read'))

  const query = useQuery({
    queryKey: ['academic', 'lesson', 'classrooms'],
    queryFn: () => classroomApi.list({ isActive: true }),
    enabled: canRead,
  })

  return {
    classrooms: computed(() => query.data.value ?? []),
    canReadClassrooms: canRead,
    isLoading: computed(() => query.isPending.value && canRead.value),
    isError: computed(() => query.isError.value),
    isFetching: computed(() => query.isFetching.value),
    refetch: () => query.refetch(),
  }
}
