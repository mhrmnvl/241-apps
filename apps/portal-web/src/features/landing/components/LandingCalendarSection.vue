<script setup lang="ts">
import { ChevronLeft, ChevronRight } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  currentMonthWib,
  currentYearWib,
  formatDate,
  formatMonthYear,
  formatWeekday,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { RouterLink } from 'vue-router'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import { usePrayerCalendar } from '@/shared/composables/usePrayerCalendar'
import { useCalendarEvents } from '../composables/useCalendarEvents'
import type { AcademicCalendarEntry } from '../types'
import { addMonths, monthDays } from '../utils/monthDays'
import PartUnavailable from '@/shared/components/PartUnavailable.vue'
import LandingSectionHead from './LandingSectionHead.vue'

const WEEKDAYS = ['Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab', 'Min']
const props = defineProps<{ entries: AcademicCalendarEntry[] }>()

const { today, hijriDate } = usePrayerCalendar()
const shown = ref({ year: currentYearWib(), month: currentMonthWib() })
const selected = ref(today.value)

const { isFailed, isLoading, isPartial, eventsOn, retry } = useCalendarEvents(
  () => props.entries,
)

const days = computed(() => monthDays(shown.value.year, shown.value.month))
const selectedEvents = computed(() => eventsOn(selected.value))

function move(step: number) {
  shown.value = addMonths(shown.value.year, shown.value.month, step)
}

function goToToday() {
  shown.value = { year: currentYearWib(), month: currentMonthWib() }
  selected.value = today.value
}

function countOf(day: string, source: 'agenda' | 'academic'): number {
  return eventsOn(day).filter((event) => event.source === source).length
}

function dayLabel(day: string): string {
  const agendas = countOf(day, 'agenda')
  const academic = countOf(day, 'academic')
  return [
    formatWeekday(day),
    formatDate(day, 'long'),
    hijriDate(day),
    agendas ? `${agendas} agenda` : null,
    academic ? `${academic} dari kalender akademik` : null,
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
        <div class="calendar-grid marker-frame">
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
              :class="{
                'calendar-day--event': countOf(day, 'agenda') > 0,
                'calendar-day--academic': countOf(day, 'academic') > 0,
              }"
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
        </div>
      </div>
      <div class="calendar-side">
        <h3 class="calendar-date arrow-room">
          {{ formatWeekday(selected) }}, {{ formatDate(selected, 'long') }}
        </h3>
        <p class="calendar-hijri-date">
          {{ hijriDate(selected) ?? '\u00a0' }}
        </p>
        <span
          class="calendar-note marker-note"
          aria-hidden="true"
          >tanggal ini</span
        >
        <ul
          v-if="selectedEvents.length"
          class="calendar-events"
        >
          <li
            v-for="event in selectedEvents"
            :key="event.key"
          >
            <Badge
              :class="`calendar-source calendar-source--${event.source}`"
              >{{
                event.source === 'agenda' ? 'Agenda' : 'Kalender akademik'
              }}</Badge
            >
            <Button
              v-if="event.href"
              variant="link"
              as-child
              ><RouterLink :to="event.href">{{
                event.title
              }}</RouterLink></Button
            >
            <strong v-else>{{ event.title }}</strong>
            <p>{{ event.detail }}</p>
          </li>
        </ul>
        <PartUnavailable
          v-if="isFailed"
          :retry="retry"
        />
        <p
          v-else-if="isLoading"
          role="status"
          class="calendar-events"
        >
          Memuat agenda...
        </p>
        <div
          v-else-if="selectedEvents.length === 0"
          class="calendar-events"
        >
          {{
            isPartial
              ? 'Tidak ada di sini, tetapi belum semua agenda dimuat.'
              : 'Tidak ada agenda di tanggal ini.'
          }}
        </div>
        <div class="calendar-actions">
          <Button
            variant="link"
            as-child
          >
            <RouterLink to="/agenda">Lihat semua agenda</RouterLink>
          </Button>
          <Button
            variant="link"
            as-child
          >
            <RouterLink to="/prayer-times">Lihat jadwal salat</RouterLink>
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
    </div>
    <ChoiceArrow
      :choice="`${shown.month} ${selected}`"
      from=".calendar-day[aria-pressed='true']"
      to=".calendar-date"
    />
  </section>
</template>
