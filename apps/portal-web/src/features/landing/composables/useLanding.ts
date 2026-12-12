import { toValue, type MaybeRefOrGetter } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { landingApi } from '../api/landingApi'

export const landingKeys = {
  all: ['portal', 'landing'] as const,
  schoolProfile: () => [...landingKeys.all, 'school-profile'] as const,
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
