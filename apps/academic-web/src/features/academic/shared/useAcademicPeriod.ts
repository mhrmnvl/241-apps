import { computed, watch } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import {
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { semesterApi } from '@/features/academic/semester'
import { queryKeys } from '@/shared/queryKeys'

export function usePeriodSemesters() {
  const { can } = useRoleGuard()
  const canRead = computed(() => can('semesters.read'))
  const query = useQuery({
    queryKey: queryKeys.semestersAll,
    queryFn: () => semesterApi.list(),
    enabled: canRead,
  })
  const semesters = computed(() =>
    canRead.value
      ? [...(query.data.value ?? [])].sort(
          (a, b) => a.type.sequence - b.type.sequence,
        )
      : [],
  )
  return { canRead, semesters, query }
}

export function useAcademicPeriod() {
  const { canRead, semesters, query } = usePeriodSemesters()
  const selected = useQueryState('semesterId', queryString())
  const semester = computed(
    () =>
      semesters.value.find((s) => s.id === selected.value) ??
      findActive(semesters.value),
  )
  const semesterId = computed(() => semester.value?.id)
  const yearId = computed(() => semester.value?.academicYearId)
  const ready = computed(() => !canRead.value || query.isSuccess.value)
  watch(
    semesterId,
    (id) => {
      if (id) selected.value = id
    },
    { immediate: true },
  )
  return {
    canRead,
    semesters,
    query,
    semester,
    semesterId,
    yearId,
    selected,
    ready,
  }
}
