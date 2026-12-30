<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import {
  formatDate,
  formatWeekday,
  toTimeInput,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { usePrayerCalendar } from '@/shared/composables/usePrayerCalendar'
import { shiftDay } from '@/shared/utils/dayMath'
import {
  clockLabel,
  minutesOfDay,
  nextPrayer,
} from '@/shared/utils/prayerCalendar'

const { now, today, isPending, hijriDate, prayerTimes } = usePrayerCalendar()

const prayer = computed(
  () =>
    nextPrayer(
      prayerTimes(today.value),
      minutesOfDay(toTimeInput(now.value)),
    ) ?? prayerTimes(shiftDay(today.value, 1))[0],
)
</script>

<template>
  <aside
    class="today"
    aria-label="Hari ini"
  >
    <p class="today-heading">Hari ini</p>
    <p class="today-date">
      {{ formatWeekday(today) }}, {{ formatDate(today, 'long') }}
      <span class="today-hijri">{{ hijriDate(today) ?? '\u00a0' }}</span>
    </p>
    <p
      v-if="prayer || isPending"
      class="today-prayer"
    >
      <template v-if="prayer">
        {{ prayer.name }} pukul
        <strong>{{ clockLabel(prayer.minutes) }}</strong>
      </template>
      <template v-else>&nbsp;</template>
    </p>
    <Button
      variant="link"
      as-child
      ><RouterLink to="/explore"> Buka Ruang jelajah </RouterLink></Button
    >
  </aside>
</template>
