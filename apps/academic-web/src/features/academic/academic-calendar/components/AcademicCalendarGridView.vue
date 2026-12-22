<script setup lang="ts">
import { MONTH_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import { computed, ref } from 'vue'
import {
  DayGrid,
  EventCalendar,
  Interaction,
  type Calendar,
} from '@event-calendar/vue'
import '@event-calendar/vue/index.css'
import { Loader2 } from '@lucide/vue'
import { useMediaQuery } from '@vueuse/core'
import '../styles/academic-calendar.css'
import type { CalendarEventData, DateClickInfo } from '../types'
import CalendarToolbar from './CalendarToolbar.vue'
import {
  buildCalendarYears,
  holidayTheme,
  mapEventsForEventCalendar,
} from './calendarGridOptions'

const props = withDefaults(
  defineProps<{
    events: CalendarEventData[]
    isLoading?: boolean
    weeklyHolidays?: number[]
  }>(),
  { isLoading: false, weeklyHolidays: () => [] },
)

const emit = defineEmits<{
  'date-click': [info: DateClickInfo]
  'event-click': [event: CalendarEventData]
}>()

const calendarRef = ref<InstanceType<typeof EventCalendar> | null>(null)
const now = new Date()
const currentMonth = ref<string>(String(now.getMonth()))
const currentYear = ref<string>(String(now.getFullYear()))
const isMobile = useMediaQuery('(max-width: 640px)')
const years = buildCalendarYears(now.getFullYear())

const plugins = [DayGrid, Interaction]

const calendarOptions = computed<Calendar.Options>(() => ({
  view: 'dayGridMonth',
  locale: 'id',
  headerToolbar: { start: '', center: '', end: '' },
  dayHeaderFormat: { weekday: isMobile.value ? 'short' : 'long' },
  events: mapEventsForEventCalendar(props.events),
  height: 'auto',
  theme: holidayTheme(props.weeklyHolidays),
  dateClick: (info: Calendar.DateClickInfo) => {
    emit('date-click', { dateStr: info.dateStr })
  },
  eventClick: (info: Calendar.EventClickInfo) => {
    const matched = props.events.find(
      (item) => item.id === String(info.event.id),
    )
    if (matched) emit('event-click', matched)
  },
  datesSet: (info: Calendar.DatesSetInfo) => {
    const currentDate = info.view.currentStart
    currentMonth.value = String(currentDate.getMonth())
    currentYear.value = String(currentDate.getFullYear())
  },
}))

function goToDate(date: Date) {
  calendarRef.value?.setOption('date', date)
}

function handlePrev() {
  calendarRef.value?.prev()
}

function handleNext() {
  calendarRef.value?.next()
}

function handleToday() {
  goToDate(new Date())
}

function handleMonthChange(val: string) {
  currentMonth.value = val
  goToDate(new Date(Number(currentYear.value), Number(val), 1))
}

function handleYearChange(val: string) {
  currentYear.value = val
  goToDate(new Date(Number(val), Number(currentMonth.value), 1))
}
</script>

<template>
  <div
    class="calendar-override relative min-h-[500px] w-full rounded-b-2xl bg-background p-3 sm:p-6"
  >
    <CalendarToolbar
      :current-month="currentMonth"
      :current-year="currentYear"
      :months="MONTH_NAMES"
      :years="years"
      @prev="handlePrev"
      @next="handleNext"
      @today="handleToday"
      @month-change="handleMonthChange"
      @year-change="handleYearChange"
    />

    <div
      v-if="isLoading"
      class="absolute inset-0 z-10 flex items-center justify-center rounded-lg bg-background/50 backdrop-blur-sm"
    >
      <div class="flex items-center gap-2 text-primary">
        <Loader2 class="size-6 animate-spin" />
        <span class="font-medium">Memuat kalender...</span>
      </div>
    </div>

    <EventCalendar
      ref="calendarRef"
      :plugins="plugins"
      :options="calendarOptions"
    />
  </div>
</template>
