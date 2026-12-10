import { computed, onMounted, onUnmounted, ref } from 'vue'

const HIJRI_MONTHS = [
  'Muharram',
  'Safar',
  'Rabiul Awal',
  'Rabiul Akhir',
  'Jumadil Awal',
  'Jumadil Akhir',
  'Rajab',
  "Sya'ban",
  'Ramadhan',
  'Syawal',
  "Dzulqa'dah",
  'Dzulhijjah',
]

const todayFormatter = new Intl.DateTimeFormat('id-ID', {
  weekday: 'long',
  day: 'numeric',
  month: 'long',
  year: 'numeric',
})

const timeFormatter = new Intl.DateTimeFormat('id-ID', {
  hour: '2-digit',
  minute: '2-digit',
})

const hijriFormatter = new Intl.DateTimeFormat(
  'en-u-ca-islamic-umalqura-nu-latn',
  {
    day: 'numeric',
    month: 'numeric',
    year: 'numeric',
  },
)

export function useLauncherClock() {
  const now = ref(new Date())
  let clock: ReturnType<typeof setInterval> | undefined

  const greeting = computed(() => {
    const hour = now.value.getHours()
    if (hour < 11) return 'Selamat pagi'
    if (hour < 15) return 'Selamat siang'
    if (hour < 18) return 'Selamat sore'
    return 'Selamat malam'
  })

  const today = computed(() => todayFormatter.format(now.value))
  const time = computed(() => timeFormatter.format(now.value))

  const hijri = computed(() => {
    const parts = hijriFormatter.formatToParts(now.value)
    const readPart = (type: string) =>
      Number(parts.find((item) => item.type === type)?.value)
    const monthName = HIJRI_MONTHS[readPart('month') - 1] ?? ''
    return `${readPart('day')} ${monthName} ${readPart('year')} H`
  })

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
