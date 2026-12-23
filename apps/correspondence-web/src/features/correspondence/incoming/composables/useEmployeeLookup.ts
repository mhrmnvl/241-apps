import { computed, type ComputedRef, onScopeDispose, ref, watch } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { incomingService } from '../services/incomingService'

export function useEmployeeLookup(
  searchTerm: ComputedRef<string>,
  enabled: ComputedRef<boolean>,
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

  const employeesQuery = useQuery({
    queryKey: computed(() => [
      'correspondence',
      'lookup-employees',
      'incoming',
      debouncedSearch.value.trim(),
    ]),
    queryFn: () =>
      incomingService.searchEmployees({
        search: debouncedSearch.value.trim() || undefined,
        limit: 20,
      }),
    enabled,
  })

  const degraded = computed(
    () =>
      Boolean(employeesQuery.isError.value) ||
      Boolean(employeesQuery.data.value?.degraded),
  )

  return {
    employees: computed(() => employeesQuery.data.value?.items ?? []),
    isPending: employeesQuery.isPending,
    isError: employeesQuery.isError,
    degraded,
    refetch: employeesQuery.refetch,
  }
}
