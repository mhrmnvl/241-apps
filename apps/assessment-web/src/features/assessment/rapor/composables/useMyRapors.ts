import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { raporApi } from '../api/raporApi'
import { raporKeys } from '../queryKeys'

export function useMyRapors() {
  const query = useQuery({
    queryKey: raporKeys.mine(),
    queryFn: () => raporApi.listAllMine(),
  })

  const rapors = computed(() => query.data.value?.data ?? [])
  const summary = computed(() => query.data.value?.meta?.summary ?? null)

  return {
    rapors,
    summary,
    loading: query.isPending,
  }
}
