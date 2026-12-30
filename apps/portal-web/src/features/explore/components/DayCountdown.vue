<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import {
  formatDate,
  formatWeekday,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { usePrayerCalendar } from '@/shared/composables/usePrayerCalendar'
import { upcomingDays } from '../utils/specialDays'

const { today, hijriDate } = usePrayerCalendar()

const days = computed(() => upcomingDays(today.value, hijriDate))
const chosen = ref('')
const active = computed(
  () => days.value.find(({ name }) => name === chosen.value) ?? days.value[0],
)
</script>

<template>
  <article
    class="countdown"
    aria-labelledby="countdown-title"
  >
    <h3
      id="countdown-title"
      class="tool-title"
    >
      Hari yang dinanti
    </h3>
    <div
      v-if="active"
      class="countdown-active"
      role="status"
    >
      <p class="countdown-number">
        <template v-if="active.daysLeft === 0">Hari ini</template>
        <template v-else>{{ active.daysLeft }} hari</template>
      </p>
      <p class="countdown-name">
        {{ active.daysLeft === 0 ? active.name : `menuju ${active.name}` }}
      </p>
      <p class="tool-lead">
        {{ formatWeekday(active.date) }}, {{ formatDate(active.date, 'long') }}.
        {{ active.text }}
      </p>
    </div>
    <div class="explorer-tabs">
      <Button
        v-for="day in days"
        :key="day.name"
        :variant="day.name === active?.name ? 'default' : 'outline'"
        type="button"
        :aria-pressed="day.name === active?.name"
        @click="chosen = day.name"
      >
        {{ day.name }}
      </Button>
    </div>
    <p class="tool-note">
      Tanggal hari besar Islam mengikuti hitungan kalender dan dapat berbeda
      dengan penetapan resmi.
    </p>
  </article>
</template>
