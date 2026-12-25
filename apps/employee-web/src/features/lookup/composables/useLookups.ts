import { useQuery } from '@tanstack/vue-query'
import type { MaybeRefOrGetter } from 'vue'
import { toValue } from 'vue'
import { lookupApi } from '../api/lookupApi'

const LOOKUP_STALE_MS = 5 * 60_000

export const lookupKeys = {
  employees: ['lookup', 'employees'] as const,
  students: ['lookup', 'students'] as const,
}

export function useEmployeeLookup(enabled: MaybeRefOrGetter<boolean> = true) {
  return useQuery({
    queryKey: lookupKeys.employees,
    queryFn: () => lookupApi.listEmployees(),
    staleTime: LOOKUP_STALE_MS,
    enabled: () => toValue(enabled),
  })
}

export function useStudentLookup(enabled: MaybeRefOrGetter<boolean> = true) {
  return useQuery({
    queryKey: lookupKeys.students,
    queryFn: () => lookupApi.listStudents(),
    staleTime: LOOKUP_STALE_MS,
    enabled: () => toValue(enabled),
  })
}
