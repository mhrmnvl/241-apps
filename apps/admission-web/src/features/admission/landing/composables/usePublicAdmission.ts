import { REFERENCE_EXPIRY_MS } from '@mts241alikhlash/platform/reference-data'
import { useQuery } from '@tanstack/vue-query'
import { computed } from 'vue'
import { admissionKeys } from '../../shared/queryKeys'
import { getActiveDownloads, getActiveWaves } from '../api/landingPublicApi'

export function usePublicAdmission() {
  const wavesQuery = useQuery({
    queryKey: admissionKeys.public.activeWaves(),
    queryFn: getActiveWaves,
    staleTime: REFERENCE_EXPIRY_MS.admissionWaves,
    retry: false,
  })

  const downloadsQuery = useQuery({
    queryKey: admissionKeys.public.activeDownloads(),
    queryFn: getActiveDownloads,
    staleTime: 5 * 60_000,
    retry: false,
  })

  return {
    waves: computed(() => wavesQuery.data.value?.waves ?? []),
    documentTypes: computed(() => wavesQuery.data.value?.documentTypes ?? []),
    downloads: computed(() => downloadsQuery.data.value ?? []),
    isLoading: computed(() => wavesQuery.isPending.value),
    hasError: computed(() => wavesQuery.isError.value),
    refetchWaves: wavesQuery.refetch,
    hasDownloadsError: computed(() => downloadsQuery.isError.value),
    refetchDownloads: downloadsQuery.refetch,
  }
}
