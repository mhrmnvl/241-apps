import { computed, type ComputedRef, onScopeDispose, ref, watch } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { outgoingService } from '../services/outgoingService'
import type { DirectoryLookupMode } from '../types'

export function useDirectoryLookup(
  mode: ComputedRef<DirectoryLookupMode>,
  searchTerm: ComputedRef<string>,
) {
  const debouncedSearch = ref(searchTerm.value)
  let timer: ReturnType<typeof setTimeout> | undefined

  watch(searchTerm, (next) => {
    if (timer) clearTimeout(timer)
    timer = setTimeout(() => {
      debouncedSearch.value = next
    }, 200)
  })

  onScopeDispose(() => {
    if (timer) {
      clearTimeout(timer)
      timer = undefined
    }
  })

  const studentsQuery = useQuery({
    queryKey: computed(() => [
      'correspondence',
      'lookup-students',
      debouncedSearch.value.trim(),
    ]),
    queryFn: () =>
      outgoingService.searchStudents({
        search: debouncedSearch.value.trim() || undefined,
        limit: 20,
      }),
    enabled: computed(() => mode.value === 'STUDENT'),
  })

  const employeesQuery = useQuery({
    queryKey: computed(() => [
      'correspondence',
      'lookup-employees',
      debouncedSearch.value.trim(),
    ]),
    queryFn: () =>
      outgoingService.searchEmployees({
        search: debouncedSearch.value.trim() || undefined,
        limit: 20,
      }),
    enabled: computed(
      () => mode.value === 'EMPLOYEE' || mode.value === 'EMPLOYEES_MULTI',
    ),
  })

  const activeQuery = computed(() =>
    mode.value === 'STUDENT' ? studentsQuery : employeesQuery,
  )

  const degraded = computed(() => {
    if (activeQuery.value.isError.value) return true
    if (mode.value === 'STUDENT') {
      return Boolean(studentsQuery.data.value?.degraded)
    }
    return Boolean(employeesQuery.data.value?.degraded)
  })

  return {
    students: computed(() => studentsQuery.data.value?.items ?? []),
    employees: computed(() => employeesQuery.data.value?.items ?? []),
    isPending: computed(() => activeQuery.value.isPending.value),
    isError: computed(() => activeQuery.value.isError.value),
    degraded,
    refetch: () => activeQuery.value.refetch(),
  }
}
