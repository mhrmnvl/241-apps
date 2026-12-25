import { computed, ref, watch } from 'vue'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { classroomApi } from '@/features/lookup/classroom'
import { useSemestersQuery } from '@/features/lookup/semester'
import { subjectApi } from '@/features/lookup/subject'
import { loadAssignments } from '@/features/lookup/teaching-assignment'
import { loadFailure } from '@/shared/api/loadFailure'
import { assessmentItemQueryKeys } from '../queryKeys'
import { queryKeys } from '@/shared/queryKeys'

export function useAssessmentContext() {
  const { can } = useRoleGuard()
  const selectedSemesterId = ref<string | null>(null)

  const semestersQuery = useSemestersQuery()
  const semesters = computed(() => semestersQuery.data.value ?? [])

  watch(
    semesters,
    (list) => {
      if (selectedSemesterId.value || list.length === 0) return
      const chosen = findActive(list)
      selectedSemesterId.value = chosen?.id ?? null
    },
    { immediate: true },
  )

  const classroomsQuery = useQuery({
    queryKey: queryKeys.classrooms,
    queryFn: () => classroomApi.listAll(),
    enabled: computed(() => can('classrooms.read')),
    staleTime: 5 * 60_000,
  })

  const subjectsQuery = useQuery({
    queryKey: queryKeys.subjects,
    queryFn: () => subjectApi.listAll(),
    enabled: computed(() => can('subjects.read')),
    staleTime: 5 * 60_000,
  })

  const assignmentsQuery = useQuery({
    queryKey: computed(() =>
      assessmentItemQueryKeys.assignments(selectedSemesterId.value),
    ),
    queryFn: async () => {
      if (!selectedSemesterId.value) return []
      const res = await loadAssignments({
        semesterId: selectedSemesterId.value,
      })
      return res.rows
    },
    enabled: computed(() => Boolean(selectedSemesterId.value)),
  })

  const classrooms = computed(() => classroomsQuery.data.value ?? [])
  const subjects = computed(() => subjectsQuery.data.value ?? [])
  const assignments = computed(() => assignmentsQuery.data.value ?? [])
  const relatedLoading = computed(
    () =>
      semestersQuery.isLoading.value ||
      classroomsQuery.isLoading.value ||
      subjectsQuery.isLoading.value ||
      assignmentsQuery.isLoading.value,
  )

  return {
    failure: loadFailure(
      semestersQuery,
      classroomsQuery,
      subjectsQuery,
      assignmentsQuery,
    ),
    semesters,
    selectedSemesterId,
    classrooms,
    subjects,
    assignments,
    relatedLoading,
  }
}
