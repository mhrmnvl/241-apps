<script setup lang="ts">
import { useQueryState } from '@mts241alikhlash/web-shared/composables/useQueryState'
import {
  formatMonthYear,
  toTimeInput,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import {
  formatIdentityAddress,
  usePublicSchoolProfileQuery,
} from '@/features/landing'
import mosque from '@/features/landing/assets/coretan-campus-mosque.svg'
import LandingInnerHead from '@/features/landing/components/LandingInnerHead.vue'
import { schoolNameLines } from '@/features/landing/utils/unbroken'
import { usePrayerCalendar } from '@/shared/composables/usePrayerCalendar'
import { usePrayerMonth } from '@/shared/composables/usePrayerMonth'
import { shiftDay } from '@/shared/utils/dayMath'
import {
  hijriMonthsLabel,
  minutesOfDay,
  upcomingPrayer,
} from '@/shared/utils/prayerCalendar'
import PrayerMonthSection from '../components/PrayerMonthSection.vue'
import PrayerToday from '../components/PrayerToday.vue'
import QiblaSection from '../components/QiblaSection.vue'
import { offeredMonths } from '../utils/offeredMonths'
import '../styles/prayer-times.css'

const { data: profile } = usePublicSchoolProfileQuery()
const {
  now,
  today,
  calendar,
  isError,
  isPending,
  refetch,
  hijriDate,
  prayerTimes,
} = usePrayerCalendar()

const next = computed(() =>
  upcomingPrayer(
    prayerTimes(today.value),
    prayerTimes(shiftDay(today.value, 1)),
    minutesOfDay(toTimeInput(now.value)),
  ),
)
const bearing = computed(() => {
  const degrees = calendar.value?.prayer?.qiblaBearing
  return degrees === undefined ? null : Math.round(degrees)
})

const schoolName = computed(() =>
  schoolNameLines(profile.value?.identity?.name ?? 'MTs Persis 241 Al-Ikhlash'),
)

const askedMonth = useQueryState('month', {
  defaultValue: '',
  parse: (raw) => raw ?? '',
  serialize: (value: string) => value || undefined,
})
const months = computed(() => offeredMonths(today.value))
const position = computed(() =>
  Math.max(months.value.indexOf(askedMonth.value), 0),
)
const month = computed(() => months.value[position.value] ?? '')
const monthTitle = computed(() => {
  const [year = 0, number = 0] = month.value.split('-').map(Number)
  return formatMonthYear(year, number)
})
const {
  data: prayerMonth,
  isError: isMonthError,
  refetch: refetchMonth,
} = usePrayerMonth(month)
const days = computed(() => prayerMonth.value?.days ?? [])
const hijriMonths = computed(() =>
  hijriMonthsLabel(
    days.value.map(({ date }) => date),
    calendar.value?.hijriMonths ?? [],
  ),
)

function move(step: number) {
  const target = position.value + step
  askedMonth.value = target === 0 ? '' : (months.value[target] ?? '')
}

function print() {
  window.print()
}
</script>

<template>
  <div class="landing-home-canvas prayer-page">
    <LandingInnerHead title="Jadwal salat">
      <img
        :src="mosque"
        alt=""
      />
    </LandingInnerHead>
    <PrayerToday
      :today="today"
      :hijri-date="hijriDate(today)"
      :times="prayerTimes(today)"
      :next="next"
      :is-error="isError"
      :is-pending="isPending"
      @retry="refetch"
    />
    <PrayerMonthSection
      :title="monthTitle"
      :hijri-months="hijriMonths"
      :days="days"
      :today="today"
      :hijri-date="hijriDate"
      :school-name="schoolName"
      :place="formatIdentityAddress(profile?.identity)"
      :has-before="position > 0"
      :has-after="position < months.length - 1"
      :is-error="isMonthError"
      @move="move"
      @print="print"
      @retry="refetchMonth"
    />
    <QiblaSection
      v-if="bearing !== null"
      :bearing="bearing"
    />
  </div>
</template>
