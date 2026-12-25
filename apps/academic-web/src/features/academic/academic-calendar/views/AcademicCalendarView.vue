<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { useAcademicSetting } from '@/features/academic/academic-setting'
import AcademicCalendarDetailDialog from '../components/AcademicCalendarDetailDialog.vue'
import AcademicCalendarGridView from '../components/AcademicCalendarGridView.vue'
import AcademicCalendarSidebar from '../components/AcademicCalendarSidebar.vue'
import { useAcademicCalendars } from '../composables/useAcademicCalendars'
import { usePreservedScroll } from '../composables/usePreservedScroll'
import type { CalendarEventData, DateClickInfo } from '../types'

const router = useRouter()

const selectedEvent = ref<CalendarEventData | null>(null)
const isDetailOpen = ref(false)
const calendarArea = ref<HTMLElement | null>(null)
usePreservedScroll(isDetailOpen, calendarArea)

const {
  events,
  todayEvents,
  upcomingEvents,
  isLoading,
  isFetching,
  errorMessage,
  canCreate,
  canUpdate,
  refetch,
} = useAcademicCalendars()

const { weeklyHolidays } = useAcademicSetting()

function handleDateClick(info: DateClickInfo) {
  if (!canCreate.value) return
  void router.push({
    name: 'academic-calendar-create',
    query: { date: info.dateStr },
  })
}

function handleEventClick(event: CalendarEventData) {
  selectedEvent.value = event
  isDetailOpen.value = true
}

function handleEditEvent(event: CalendarEventData) {
  void router.push({
    name: 'academic-calendar-edit',
    params: { id: event.id },
  })
}
</script>

<template>
  <PageCard title="Kalender Akademik">
    <ServiceUnavailable
      v-if="errorMessage"
      subject="Kalender akademik"
      :message="errorMessage"
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />

    <div
      v-else
      ref="calendarArea"
      class="grid grid-cols-1 gap-4 lg:grid-cols-4"
    >
      <AcademicCalendarSidebar
        :today-events="todayEvents"
        :upcoming-events="upcomingEvents"
        @event-click="handleEventClick"
      />

      <AcademicCalendarGridView
        class="lg:col-span-3"
        :events="events"
        :is-loading="isLoading"
        :weekly-holidays="weeklyHolidays"
        @date-click="handleDateClick"
        @event-click="handleEventClick"
      />
    </div>

    <template #dialogs>
      <AcademicCalendarDetailDialog
        v-model:open="isDetailOpen"
        :event="selectedEvent"
        :can-manage="canUpdate"
        @edit="handleEditEvent"
      />
    </template>
  </PageCard>
</template>
