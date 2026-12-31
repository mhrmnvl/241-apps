import { todayWib, toWibIso } from '@mts241alikhlash/web-shared/utils/format'
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { shiftDay } from '../utils/dayMath'

export function useTodayWib() {
  const today = ref(todayWib())
  let timer: ReturnType<typeof setTimeout> | undefined

  function refresh() {
    clearTimeout(timer)
    const now = new Date()
    const day = todayWib(now)
    today.value = day
    const midnight = Date.parse(toWibIso(shiftDay(day, 1), '00:00'))
    timer = setTimeout(refresh, midnight - now.getTime())
  }

  function refreshWhenVisible() {
    if (!document.hidden) refresh()
  }

  onMounted(() => {
    refresh()
    document.addEventListener('visibilitychange', refreshWhenVisible)
  })
  onBeforeUnmount(() => {
    clearTimeout(timer)
    document.removeEventListener('visibilitychange', refreshWhenVisible)
  })

  return today
}
