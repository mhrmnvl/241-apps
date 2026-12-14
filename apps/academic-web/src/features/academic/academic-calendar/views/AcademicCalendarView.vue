<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { Card, CardHeader, CardTitle } from '@mts241alikhlash/ui/card'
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
const pageRoot = ref<HTMLElement | null>(null)
usePreservedScroll(isDetailOpen, pageRoot)

const {
  events,
  todayEvents,
  upcomingEvents,
  isLoading,
  isError,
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
  <div
    ref="pageRoot"
    class="space-y-6 p-4 sm:p-6"
  >
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <div>
          <CardTitle size="lg">Kalender Akademik</CardTitle>
        </div>
      </CardHeader>

      <div
        v-if="isError"
        class="p-6"
      >
        <Alert
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat kalender akademik</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>{{ errorMessage }}</span>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>
      </div>

      <div
        v-else
        class="grid grid-cols-1 gap-6 p-6 lg:grid-cols-4"
      >
        <div class="lg:col-span-1">
          <AcademicCalendarSidebar
            :today-events="todayEvents"
            :upcoming-events="upcomingEvents"
            @event-click="handleEventClick"
          />
        </div>

        <div
          class="rounded-2xl border bg-background p-4 shadow-sm md:p-6 lg:col-span-3"
        >
          <AcademicCalendarGridView
            :events="events"
            :is-loading="isLoading"
            :weekly-holidays="weeklyHolidays"
            @date-click="handleDateClick"
            @event-click="handleEventClick"
          />
        </div>
      </div>
    </Card>

    <AcademicCalendarDetailDialog
      v-model:open="isDetailOpen"
      :event="selectedEvent"
      :can-manage="canUpdate"
      @edit="handleEditEvent"
    />
  </div>
</template>
