<script setup lang="ts">
import { computed, ref } from 'vue'
import type {
  CalendarOptions,
  DatesSetArg,
  DayCellContentArg,
  DayHeaderContentArg,
  EventClickArg,
} from '@fullcalendar/core'
import idLocale from '@fullcalendar/core/locales/id'
import dayGridPlugin from '@fullcalendar/daygrid'
import type { DateClickArg } from '@fullcalendar/interaction'
import interactionPlugin from '@fullcalendar/interaction'
import FullCalendar from '@fullcalendar/vue3'
import { Loader2 } from '@lucide/vue'
import { useMediaQuery } from '@vueuse/core'
import '../styles/academic-calendar.css'
import type { CalendarEventData, DateClickInfo } from '../types'
import CalendarToolbar from './CalendarToolbar.vue'
import {
  buildCalendarYears,
  CALENDAR_MONTHS,
  mapEventsForFullCalendar,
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

const calendarRef = ref<InstanceType<typeof FullCalendar> | null>(null)
const now = new Date()
const currentMonth = ref<string>(String(now.getMonth()))
const currentYear = ref<string>(String(now.getFullYear()))
const isMobile = useMediaQuery('(max-width: 640px)')
const years = buildCalendarYears(now.getFullYear())

function isHolidayWeekday(date: Date): boolean {
  return props.weeklyHolidays.includes(date.getDay())
}

const calendarEvents = computed(() => mapEventsForFullCalendar(props.events))

const calendarOptions = computed<CalendarOptions>(() => ({
  plugins: [dayGridPlugin, interactionPlugin],
  initialView: 'dayGridMonth',
  locale: idLocale,
  headerToolbar: false,
  dayHeaderFormat: {
    weekday: isMobile.value ? 'short' : 'long',
  },
  events: calendarEvents.value,
  height: 'auto',
  dayCellClassNames: (arg: DayCellContentArg) =>
    isHolidayWeekday(arg.date) ? ['fc-day-holiday'] : [],
  dayHeaderClassNames: (arg: DayHeaderContentArg) =>
    isHolidayWeekday(arg.date) ? ['fc-day-holiday'] : [],
  selectable: true,
  dateClick: (info: DateClickArg) => {
    emit('date-click', { dateStr: info.dateStr })
  },
  eventClick: (info: EventClickArg) => {
    const matched = props.events.find((item) => item.id === info.event.id)
    if (matched) emit('event-click', matched)
  },
  datesSet: (info: DatesSetArg) => {
    const currentDate = info.view.calendar.getDate()
    currentMonth.value = String(currentDate.getMonth())
    currentYear.value = String(currentDate.getFullYear())
  },
}))

function handlePrev() {
  calendarRef.value?.getApi().prev()
}

function handleNext() {
  calendarRef.value?.getApi().next()
}

function handleToday() {
  calendarRef.value?.getApi().today()
}

function handleMonthChange(val: string) {
  currentMonth.value = val
  calendarRef.value
    ?.getApi()
    .gotoDate(new Date(Number(currentYear.value), Number(val), 1))
}

function handleYearChange(val: string) {
  currentYear.value = val
  calendarRef.value
    ?.getApi()
    .gotoDate(new Date(Number(val), Number(currentMonth.value), 1))
}
</script>

<template>
  <div
    class="calendar-override relative min-h-[500px] w-full rounded-b-2xl bg-background p-3 sm:p-6"
  >
    <CalendarToolbar
      :current-month="currentMonth"
      :current-year="currentYear"
      :months="CALENDAR_MONTHS"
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

    <FullCalendar
      ref="calendarRef"
      :options="calendarOptions"
    />
  </div>
</template>
