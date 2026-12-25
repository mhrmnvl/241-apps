import { computed, ref, watch } from 'vue'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { useQuery } from '@tanstack/vue-query'
import { clearanceService } from '../services/clearanceService'
import { queryKeys } from '@/shared/queryKeys'

export function useClearance() {
  const selectedSemesterId = ref<string>('')
  const selectedClassroomId = ref<string>('')

  const semestersQuery = useQuery({
    queryKey: queryKeys.refSemesters,
    queryFn: () => clearanceService.listSemesters(),
  })

  const classroomsQuery = useQuery({
    queryKey: queryKeys.refClassrooms,
    queryFn: () => clearanceService.listClassrooms(),
  })

  watch(
    () => semestersQuery.data.value,
    (list) => {
      if (!list?.length || selectedSemesterId.value) return
      const active = findActive(list)
      if (active) selectedSemesterId.value = active.id
    },
    { immediate: true },
  )

  watch(
    () => classroomsQuery.data.value,
    (list) => {
      if (!list?.length || selectedClassroomId.value) return
      selectedClassroomId.value = list[0].id
    },
    { immediate: true },
  )

  const reportQuery = useQuery({
    queryKey: queryKeys.classroomClearanceById(
      selectedClassroomId,
      selectedSemesterId,
    ),
    queryFn: () =>
      clearanceService.getClassroom(
        selectedClassroomId.value,
        selectedSemesterId.value || undefined,
      ),
    enabled: computed(
      () =>
        Boolean(selectedClassroomId.value) && !semestersQuery.isPending.value,
    ),
  })

  async function refetch() {
    await Promise.all([
      semestersQuery.refetch(),
      classroomsQuery.refetch(),
      selectedClassroomId.value ? reportQuery.refetch() : Promise.resolve(),
    ])
  }

  return {
    selectedSemesterId,
    selectedClassroomId,
    semesters: computed(() => semestersQuery.data.value ?? []),
    classrooms: computed(() => classroomsQuery.data.value ?? []),
    report: computed(() => reportQuery.data.value ?? null),
    students: computed(() => reportQuery.data.value?.students ?? []),
    isPending: computed(
      () =>
        semestersQuery.isPending.value ||
        classroomsQuery.isPending.value ||
        reportQuery.isLoading.value,
    ),
    isError: computed(
      () =>
        semestersQuery.isError.value ||
        classroomsQuery.isError.value ||
        reportQuery.isError.value,
    ),
    refetch,
  }
}
