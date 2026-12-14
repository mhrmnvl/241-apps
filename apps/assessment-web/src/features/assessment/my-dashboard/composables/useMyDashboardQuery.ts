import { computed, type MaybeRefOrGetter, toValue } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { myDashboardApi } from '../api/myDashboardApi'
import { dashboardQueryKeys } from '../queryKeys'

export function useMyDashboardQuery(enabled: MaybeRefOrGetter<boolean>) {
  return useQuery({
    queryKey: dashboardQueryKeys.me(),
    queryFn: () => myDashboardApi.getMyDashboard(),
    enabled: computed(() => toValue(enabled)),
  })
}
