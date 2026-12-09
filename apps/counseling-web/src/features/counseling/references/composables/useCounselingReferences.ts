import { computed, onScopeDispose, ref, toValue, watch } from 'vue'
import type { MaybeRefOrGetter } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { referencesApi } from '../api/referencesApi'

const REFERENCE_STALE_MS = 5 * 60_000

interface ReferenceQueryOptions {
  enabled?: MaybeRefOrGetter<boolean>
}

function resolveEnabled(options?: ReferenceQueryOptions) {
  return computed(() =>
    options?.enabled !== undefined ? Boolean(toValue(options.enabled)) : true,
  )
}

export function useSemestersQuery(options?: ReferenceQueryOptions) {
  return useQuery({
    queryKey: ['counseling', 'references', 'semesters'],
    queryFn: () => referencesApi.listSemesters(),
    enabled: resolveEnabled(options),
    staleTime: REFERENCE_STALE_MS,
  })
}

export function useClassroomsQuery(options?: ReferenceQueryOptions) {
  return useQuery({
    queryKey: ['counseling', 'references', 'classrooms'],
    queryFn: () => referencesApi.listClassrooms(),
    enabled: resolveEnabled(options),
    staleTime: REFERENCE_STALE_MS,
  })
}

export function useEmployeesQuery(options?: ReferenceQueryOptions) {
  return useQuery({
    queryKey: ['counseling', 'references', 'employees'],
    queryFn: () => referencesApi.listEmployees(),
    enabled: resolveEnabled(options),
    staleTime: REFERENCE_STALE_MS,
  })
}

export function useSchoolProfileQuery(options?: ReferenceQueryOptions) {
  return useQuery({
    queryKey: ['counseling', 'references', 'school-profile'],
    queryFn: () => referencesApi.getSchoolProfile(),
    enabled: resolveEnabled(options),
    staleTime: REFERENCE_STALE_MS,
  })
}

export function useStudentSearchQuery(
  search: MaybeRefOrGetter<string>,
  options: {
    limit?: number
    enabled?: MaybeRefOrGetter<boolean>
    debounceMs?: number
  } = {},
) {
  const limit = options.limit ?? 20
  const debounceMs = options.debounceMs ?? 250
  const debouncedSearch = ref(toValue(search).trim())
  let timer: ReturnType<typeof setTimeout> | undefined

  watch(
    () => toValue(search),
    (next) => {
      if (timer) clearTimeout(timer)
      const trimmed = next.trim()
      if (debounceMs <= 0) {
        debouncedSearch.value = trimmed
        return
      }
      timer = setTimeout(() => {
        debouncedSearch.value = trimmed
      }, debounceMs)
    },
  )

  onScopeDispose(() => {
    if (timer) clearTimeout(timer)
  })

  return useQuery({
    queryKey: ['counseling', 'references', 'students', debouncedSearch, limit],
    queryFn: () =>
      referencesApi.searchStudents({
        search: debouncedSearch.value || undefined,
        limit,
      }),
    enabled: computed(() =>
      options.enabled !== undefined ? Boolean(toValue(options.enabled)) : true,
    ),
  })
}

export function useStudentContextQuery(
  studentId: MaybeRefOrGetter<string | null | undefined>,
) {
  const id = computed(() => toValue(studentId)?.trim() ?? '')

  return useQuery({
    queryKey: ['counseling', 'references', 'student-context', id],
    queryFn: () => referencesApi.getStudentContext(id.value),
    enabled: computed(() => id.value.length > 0),
  })
}
