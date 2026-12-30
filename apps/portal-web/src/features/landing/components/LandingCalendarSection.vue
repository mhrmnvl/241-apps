<script setup lang="ts">
import { ChevronLeft, ChevronRight } from '@lucide/vue'
import { ServiceUnavailable } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  currentMonthWib,
  currentYearWib,
  formatDate,
  formatMonthYear,
  formatWeekday,
  toDateInput,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { usePublicAgendasQuery } from '@/features/agenda'
import { usePrayerCalendar } from '@/shared/composables/usePrayerCalendar'
import { addMonths, monthDays } from '../utils/monthDays'
import LandingCalendarNote from './LandingCalendarNote.vue'
import LandingSectionHead from './LandingSectionHead.vue'

const WEEKDAYS = ['Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab', 'Min']
const { today, hijriDate } = usePrayerCalendar()
const shown = ref({ year: currentYearWib(), month: currentMonthWib() })
const selected = ref(today.value)

const upcoming = usePublicAgendasQuery({
  scope: 'upcoming',
  page: 1,
  limit: 20,
})
const past = usePublicAgendasQuery({ scope: 'past', page: 1, limit: 20 })

const isFailed = computed(() => upcoming.isError.value || past.isError.value)
const isLoading = computed(
  () => upcoming.isPending.value || past.isPending.value,
)
const isPartial = computed(() =>
  [upcoming, past].some(
    ({ data }) => data.value && data.value.meta.total > data.value.data.length,
  ),
)
const days = computed(() => monthDays(shown.value.year, shown.value.month))
const events = computed(() =>
  [...(past.data.value?.data ?? []), ...(upcoming.data.value?.data ?? [])].map(
    (event) => ({
      ...event,
      from: toDateInput(event.startTime),
      to: toDateInput(event.endTime),
    }),
  ),
)
const selectedEvents = computed(() => eventsOn(selected.value))

function eventsOn(day: string) {
  return events.value.filter(({ from, to }) => from <= day && day <= to)
}

function move(step: number) {
  shown.value = addMonths(shown.value.year, shown.value.month, step)
}

function goToToday() {
  shown.value = { year: currentYearWib(), month: currentMonthWib() }
  selected.value = today.value
}

function retry() {
  void upcoming.refetch()
  void past.refetch()
}

function dayLabel(day: string): string {
  const count = eventsOn(day).length
  return [
    formatWeekday(day),
    formatDate(day, 'long'),
    hijriDate(day),
    count ? `${count} agenda` : null,
  ]
    .filter(Boolean)
    .join(', ')
}
</script>

<template>
  <section
    id="kalender"
    class="calendar-section"
    aria-labelledby="calendar-heading"
  >
    <LandingSectionHead
      id="calendar-heading"
      title="Kalender madrasah"
      lead="Tanggal Masehi dan Hijriah berdampingan. Tanggal Hijriah dapat berbeda sehari dari penetapan resmi."
    />
    <div class="calendar-layout">
      <div class="calendar">
        <div class="calendar-bar">
          <Button
            size="icon"
            class="marker-icon"
            type="button"
            aria-label="Bulan sebelumnya"
            @click="move(-1)"
          >
            <ChevronLeft aria-hidden="true" />
          </Button>
          <p
            class="calendar-month"
            role="status"
          >
            {{ formatMonthYear(shown.year, shown.month) }}
          </p>
          <Button
            size="icon"
            class="marker-icon"
            type="button"
            aria-label="Bulan berikutnya"
            @click="move(1)"
          >
            <ChevronRight aria-hidden="true" />
          </Button>
        </div>
        <div class="calendar-grid">
          <span
            v-for="weekday in WEEKDAYS"
            :key="weekday"
            class="calendar-weekday"
            aria-hidden="true"
          >
            {{ weekday }}
          </span>
          <template
            v-for="(day, index) in days"
            :key="day ?? index"
          >
            <span v-if="!day" />
            <button
              v-else
              type="button"
              class="calendar-day"
              :class="{ 'calendar-day--event': eventsOn(day).length > 0 }"
              :aria-label="dayLabel(day)"
              :aria-pressed="day === selected"
              :aria-current="day === today ? 'date' : undefined"
              @click="selected = day"
            >
              <span>{{ Number(day.slice(8)) }}</span>
              <span class="calendar-hijri">
                {{ hijriDate(day)?.split(' ')[0] ?? '\u00a0' }}
              </span>
            </button>
          </template>
          <LandingCalendarNote
            :days="days"
            :selected="selected"
          />
        </div>
      </div>
      <div class="calendar-side">
        <h3 class="calendar-date">
          {{ formatWeekday(selected) }}, {{ formatDate(selected, 'long') }}
        </h3>
        <p class="calendar-hijri-date">
          {{ hijriDate(selected) ?? '\u00a0' }}
        </p>
        <ServiceUnavailable
          v-if="isFailed"
          subject="Agenda"
          message="Periksa koneksi internet, lalu coba lagi."
          :retry="retry"
        />
        <p
          v-else-if="isLoading"
          role="status"
          class="calendar-events"
        >
          Memuat agenda...
        </p>
        <ul
          v-else-if="selectedEvents.length"
          class="calendar-events"
        >
          <li
            v-for="event in selectedEvents"
            :key="event.id"
          >
            <Button
              variant="link"
              as-child
              ><RouterLink :to="`/agenda/${event.slug}`">
                {{ event.title }}
              </RouterLink></Button
            >
            <p>{{ event.location }}</p>
          </li>
        </ul>
        <div
          v-else
          class="calendar-events"
        >
          <template v-if="isPartial">
            <p>Tidak ada di sini, tetapi belum semua agenda dimuat.</p>
          </template>
          <template v-else>Tidak ada agenda di tanggal ini.</template>
        </div>
        <Button
          variant="link"
          as-child
        >
          <RouterLink to="/agenda">Lihat semua agenda</RouterLink>
        </Button>
        <Button
          v-if="selected !== today"
          variant="outline"
          type="button"
          @click="goToToday"
        >
          Kembali ke hari ini
        </Button>
      </div>
    </div>
  </section>
</template>
