import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { keepPreviousData, useQuery } from '@tanstack/vue-query'
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { prayerCalendarApi } from '../api/prayerCalendarApi'
import { queryKeys } from '../queryKeys'
import { hijriDateOn, prayerTimesOn } from '../utils/prayerCalendar'

const TICK_MS = 15_000
const HOUR_MS = 3_600_000
const LATE_ANSWER_MS = 60_000

export function usePrayerCalendar() {
  const now = ref(new Date())
  const today = computed(() => todayWib(now.value))
  let timer: ReturnType<typeof setInterval> | undefined

  const { data, isError, isPending, refetch } = useQuery({
    queryKey: computed(() => queryKeys.prayerCalendar(today.value)),
    queryFn: prayerCalendarApi.get,
    placeholderData: keepPreviousData,
    staleTime: HOUR_MS,
    refetchInterval: ({ state }) => {
      const firstDay = state.data?.prayer?.days[0]?.date
      return firstDay && firstDay !== today.value ? LATE_ANSWER_MS : false
    },
  })

  onMounted(() => {
    timer = setInterval(() => {
      now.value = new Date()
    }, TICK_MS)
  })
  onBeforeUnmount(() => clearInterval(timer))

  return {
    now,
    today,
    calendar: data,
    isError,
    isPending,
    refetch,
    hijriDate: (day: string) => hijriDateOn(day, data.value?.hijriMonths ?? []),
    prayerTimes: (day: string) => prayerTimesOn(day, data.value),
  }
}
