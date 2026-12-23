import {
  formatDate,
  formatHijriDate,
  formatTime,
  toTimeInput,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed, onMounted, onUnmounted, ref } from 'vue'

export function useLauncherClock() {
  const now = ref(new Date())
  let clock: ReturnType<typeof setInterval> | undefined

  const greeting = computed(() => {
    const hour = Number(toTimeInput(now.value).slice(0, 2))
    if (hour < 11) return 'Selamat pagi'
    if (hour < 15) return 'Selamat siang'
    if (hour < 18) return 'Selamat sore'
    return 'Selamat malam'
  })

  const today = computed(() => formatDate(now.value, 'weekdayLong'))
  const time = computed(() => formatTime(now.value))

  const hijri = computed(() => formatHijriDate(now.value))

  onMounted(() => {
    clock = setInterval(() => {
      now.value = new Date()
    }, 30_000)
  })

  onUnmounted(() => {
    if (clock) clearInterval(clock)
  })

  return {
    greeting,
    today,
    time,
    hijri,
  }
}
