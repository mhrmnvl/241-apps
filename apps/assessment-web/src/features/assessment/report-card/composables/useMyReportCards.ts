import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { loadFailure } from '@/shared/api/loadFailure'
import { reportCardApi } from '../api/reportCardApi'
import { reportCardKeys } from '../queryKeys'

export function useMyReportCards() {
  const query = useQuery({
    queryKey: reportCardKeys.mine(),
    queryFn: () => reportCardApi.listAllMine(),
  })

  const reportCards = computed(() => query.data.value?.data ?? [])
  const summary = computed(() => query.data.value?.meta?.summary ?? null)

  return {
    failure: loadFailure(query),
    reportCards,
    summary,
    loading: query.isPending,
  }
}
