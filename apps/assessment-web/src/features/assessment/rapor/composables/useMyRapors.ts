import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { loadFailure } from '@/shared/api/loadFailure'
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
    failure: loadFailure(query),
    rapors,
    summary,
    loading: query.isPending,
  }
}
