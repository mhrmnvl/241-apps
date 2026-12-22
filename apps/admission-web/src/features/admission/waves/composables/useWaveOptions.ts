import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { admissionKeys } from '../../shared/queryKeys'
import { listWaves } from '../api/waveApi'

export function useWaveOptions() {
  const query = useQuery({
    queryKey: admissionKeys.waves.options(),
    queryFn: () => fetchAllPages((page, limit) => listWaves({ page, limit })),
    staleTime: 60_000,
  })
  return computed(() => query.data.value ?? [])
}
