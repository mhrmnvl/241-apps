import { useQuery } from '@tanstack/vue-query'
import type { MaybeRefOrGetter } from 'vue'
import { toValue } from 'vue'
import { lookupApi } from '../api/lookupApi'
import type { CalendarEntry } from '../types'

const LOOKUP_STALE_MS = 5 * 60_000

export const lookupKeys = {
  employees: ['lookup', 'employees'] as const,
  students: ['lookup', 'students'] as const,
  academicYears: ['lookup', 'academic-years'] as const,
  calendarTypes: ['lookup', 'calendar-types'] as const,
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

export function useAcademicYearLookup(
  enabled: MaybeRefOrGetter<boolean> = true,
) {
  return useQuery({
    queryKey: lookupKeys.academicYears,
    queryFn: () => lookupApi.listAcademicYears(),
    staleTime: LOOKUP_STALE_MS,
    enabled: () => toValue(enabled),
  })
}

export function useCalendarTypeLookup(
  enabled: MaybeRefOrGetter<boolean> = true,
) {
  return useQuery({
    queryKey: lookupKeys.calendarTypes,
    queryFn: () => lookupApi.listCalendarTypes(),
    staleTime: LOOKUP_STALE_MS,
    enabled: () => toValue(enabled),
  })
}

export function fetchCalendarEntries(
  academicYearId: string,
  typeId: string,
): Promise<CalendarEntry[]> {
  return lookupApi.listCalendarEntries(academicYearId, typeId)
}
