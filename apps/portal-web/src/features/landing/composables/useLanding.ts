import { toValue, type MaybeRefOrGetter } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { EMPLOYEE_MESSAGE_KEY } from '@/features/employee-message'
import { landingApi } from '../api/landingApi'

const SERVED_FRESH_MS = 5 * 60_000

export const landingKeys = {
  all: ['portal', 'landing'] as const,
  schoolProfile: () => [...landingKeys.all, 'school-profile'] as const,
  admission: () => [...landingKeys.all, 'admission'] as const,
  libraryTitles: () => [...landingKeys.all, 'library-titles'] as const,
}

export function usePublicSchoolProfileQuery(
  enabled: MaybeRefOrGetter<boolean> = true,
) {
  return useQuery({
    queryKey: landingKeys.schoolProfile(),
    queryFn: () => landingApi.getSchoolProfile(),
    enabled: () => toValue(enabled),
    staleTime: 60_000,
  })
}

export function usePublicEmployeeMessagesQuery(
  enabled: MaybeRefOrGetter<boolean> = true,
) {
  return useQuery({
    queryKey: [...EMPLOYEE_MESSAGE_KEY, 'public'],
    queryFn: landingApi.getEmployeeMessages,
    enabled: () => toValue(enabled),
    staleTime: 60_000,
  })
}

export function usePublicAdmissionQuery(
  enabled: MaybeRefOrGetter<boolean> = true,
) {
  return useQuery({
    queryKey: landingKeys.admission(),
    queryFn: landingApi.getAdmission,
    enabled: () => toValue(enabled),
    staleTime: SERVED_FRESH_MS,
  })
}

export function useLibraryTitlesQuery(
  enabled: MaybeRefOrGetter<boolean> = true,
) {
  return useQuery({
    queryKey: landingKeys.libraryTitles(),
    queryFn: landingApi.getLibraryTitles,
    enabled: () => toValue(enabled),
    staleTime: SERVED_FRESH_MS,
  })
}
