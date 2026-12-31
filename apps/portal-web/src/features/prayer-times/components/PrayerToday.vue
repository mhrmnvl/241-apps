<script setup lang="ts">
import {
  formatDate,
  formatWeekday,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import PartUnavailable from '@/shared/components/PartUnavailable.vue'
import {
  clockLabel,
  durationLabel,
  type PrayerTime,
  type UpcomingPrayer,
} from '@/shared/utils/prayerCalendar'

const props = defineProps<{
  today: string
  hijriDate: string | null
  times: PrayerTime[]
  next: UpcomingPrayer | null
  isError: boolean
  isPending: boolean
}>()
const emit = defineEmits<{ retry: [] }>()

const windows = computed(() =>
  props.times.map((time) => {
    const isNext = time.name === props.next?.name
    return {
      name: time.name,
      clock: clockLabel(isNext ? (props.next?.minutes ?? 0) : time.minutes),
      isNext,
    }
  }),
)
</script>

<template>
  <section
    id="hari-ini"
    class="prayer-now"
    aria-labelledby="prayer-now-heading"
  >
    <div class="prayer-now-head">
      <div>
        <h2
          id="prayer-now-heading"
          class="prayer-date"
        >
          {{ formatWeekday(today) }}, {{ formatDate(today, 'long') }}
        </h2>
        <p>{{ hijriDate ?? '\u00a0' }}</p>
      </div>
      <p
        v-if="next"
        class="prayer-next"
        role="timer"
      >
        {{ next.name }}{{ next.isTomorrow ? ' besok' : '' }}
        <span class="prayer-left">{{ durationLabel(next.left) }} lagi</span>
      </p>
    </div>
    <p
      v-if="isPending"
      role="status"
      class="prayer-state"
    >
      Memuat waktu salat...
    </p>
    <PartUnavailable
      v-else-if="isError && !times.length"
      class="prayer-state"
      :retry="() => emit('retry')"
    />
    <p
      v-else-if="!times.length"
      class="prayer-state"
    >
      Waktu salat belum dapat ditampilkan. Coba lagi nanti.
    </p>
    <dl
      v-else
      class="prayer-windows"
    >
      <div
        v-for="window in windows"
        :key="window.name"
        class="prayer-window"
        :class="{ 'prayer-window--next': window.isNext }"
      >
        <dt>
          {{ window.name }}
          <span
            v-if="window.isNext"
            class="sr-only"
            >berikutnya</span
          >
        </dt>
        <dd>{{ window.clock }}</dd>
      </div>
    </dl>
  </section>
</template>
