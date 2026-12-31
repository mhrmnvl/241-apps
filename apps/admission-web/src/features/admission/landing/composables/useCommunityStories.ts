import { useQuery } from '@tanstack/vue-query'
import { computed } from 'vue'
import { admissionKeys } from '../../shared/queryKeys'
import { getCommunityStories } from '../api/landingPublicApi'

export function useCommunityStories() {
  const { data } = useQuery({
    queryKey: admissionKeys.public.communityStories(),
    queryFn: getCommunityStories,
    staleTime: 5 * 60_000,
    retry: false,
  })
  return computed(() => data.value ?? [])
}
