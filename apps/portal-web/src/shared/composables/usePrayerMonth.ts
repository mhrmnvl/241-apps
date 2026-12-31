import { useQuery } from '@tanstack/vue-query'
import { computed, type Ref } from 'vue'
import { prayerCalendarApi } from '../api/prayerCalendarApi'
import { queryKeys } from '../queryKeys'

const HOUR_MS = 3_600_000

export function usePrayerMonth(month: Ref<string>) {
  return useQuery({
    queryKey: computed(() => queryKeys.prayerMonth(month.value)),
    queryFn: () => prayerCalendarApi.getMonth(month.value),
    staleTime: HOUR_MS,
  })
}
