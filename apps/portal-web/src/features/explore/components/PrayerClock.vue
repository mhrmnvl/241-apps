<script setup lang="ts">
import { ServiceUnavailable } from '@mts241alikhlash/ui'
import {
  formatDate,
  formatWeekday,
  toTimeInput,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { usePrayerCalendar } from '@/shared/composables/usePrayerCalendar'
import {
  clockLabel,
  minutesOfDay,
  nextPrayer,
} from '@/shared/utils/prayerCalendar'

const { now, today, calendar, isError, isPending, refetch, prayerTimes } =
  usePrayerCalendar()

const minuteOfDay = computed(() => minutesOfDay(toTimeInput(now.value)))
const times = computed(() => prayerTimes(today.value))
const next = computed(() => nextPrayer(times.value, minuteOfDay.value))
const waiting = computed(() => {
  if (!next.value) return 'Isya sudah masuk. Subuh menunggu esok pagi.'
  const left = next.value.minutes - minuteOfDay.value
  const hours = Math.floor(left / 60)
  return `${next.value.name} ${hours > 0 ? `${hours} jam ` : ''}${left % 60} menit lagi`
})
const bearing = computed(() => {
  const degrees = calendar.value?.prayer?.qiblaBearing
  return degrees === undefined ? null : Math.round(degrees)
})
</script>

<template>
  <article
    class="prayer"
    aria-labelledby="prayer-title"
  >
    <div class="prayer-main">
      <h3
        id="prayer-title"
        class="tool-title"
      >
        Waktu salat di madrasah
      </h3>
      <p class="tool-lead">
        {{ formatWeekday(today) }}, {{ formatDate(today, 'long') }}
      </p>
      <p
        v-if="isPending"
        role="status"
      >
        Memuat waktu salat...
      </p>
      <ServiceUnavailable
        v-else-if="isError"
        subject="Waktu salat"
        message="Waktu salat belum dapat ditampilkan. Periksa koneksi internetmu, lalu coba lagi."
        :retry="refetch"
      />
      <p v-else-if="!times.length">
        Waktu salat belum dapat ditampilkan. Ikuti jadwal masjid.
      </p>
      <template v-else>
        <p
          class="prayer-next"
          role="status"
        >
          {{ waiting }}
        </p>
        <dl class="prayer-times">
          <div
            v-for="time in times"
            :key="time.name"
            class="prayer-time"
            :class="{ 'prayer-time--next': time.name === next?.name }"
          >
            <dt>{{ time.name }}</dt>
            <dd>{{ clockLabel(time.minutes) }}</dd>
          </div>
        </dl>
        <p class="tool-note">
          Dihitung dengan hisab Persis Times, ditambah dua menit. Kalau berbeda,
          ikuti jadwal masjid.
        </p>
      </template>
    </div>
    <figure
      v-if="bearing !== null"
      class="qibla"
    >
      <svg
        viewBox="0 0 200 200"
        role="img"
        :aria-label="`Arah kiblat ${bearing} derajat dari utara`"
      >
        <circle
          cx="100"
          cy="100"
          r="92"
          class="qibla-dial"
        />
        <text
          v-for="point in [
            { label: 'U', x: 100, y: 30 },
            { label: 'T', x: 176, y: 106 },
            { label: 'S', x: 100, y: 184 },
            { label: 'B', x: 24, y: 106 },
          ]"
          :key="point.label"
          :x="point.x"
          :y="point.y"
          text-anchor="middle"
        >
          {{ point.label }}
        </text>
        <g :transform="`rotate(${bearing} 100 100)`">
          <path
            d="M100 38L112 100H88Z"
            class="qibla-needle"
          />
          <path
            d="M100 152L112 100H88Z"
            class="qibla-tail"
          />
        </g>
      </svg>
      <figcaption>Kiblat {{ bearing }}° dari utara</figcaption>
    </figure>
  </article>
</template>
