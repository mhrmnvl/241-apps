import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { useRoute } from 'vue-router'
import { examEventService } from '@/features/exam-event/services/examEventService'
import type { ExamEvent } from '@/features/exam-event/types'
import { examRoomService } from '@/features/exam-room/services/examRoomService'
import type { RoomReportSummary } from '@/features/exam-room/types'
import {
  daysOfStaffRooms,
  type StaffDayEntry,
} from '../components/staffAttendanceColumns'
import { examPrintService } from '../services/examPrintService'
import type { PrintPack } from '../types'
import { filterPrintEvents, readRouteParam } from '../utils/printViewHelpers'

export function useStaffAttendanceData() {
  const route = useRoute()
  const events = ref<ExamEvent[]>([])
  const eventsLoaded = ref(false)
  const pack = ref<PrintPack | null>(null)
  const dataForEvent = ref<string | null>(null)
  const loadingEvents = ref(false)
  const loadingData = ref(false)
  const error = ref<string | null>(null)
  const semesterId = ref('')
  const status = ref('ALL')
  const search = ref('')
  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const reports = ref<RoomReportSummary[]>([])

  const loading = computed(() => loadingEvents.value || loadingData.value)
  const eventId = computed(() => readRouteParam(route, 'eventId'))
  const activeEvent = computed(
    () => events.value.find((event) => event.id === eventId.value) ?? null,
  )
  const hasEventData = computed(
    () =>
      dataForEvent.value !== null &&
      dataForEvent.value === activeEvent.value?.id,
  )
  const days = computed<StaffDayEntry[]>(() =>
    hasEventData.value ? daysOfStaffRooms(pack.value?.rooms ?? []) : [],
  )
  const filteredEvents = computed(() =>
    filterPrintEvents(
      events.value,
      semesterId.value,
      status.value,
      search.value,
    ),
  )
  const filteredDays = computed(() => {
    const keyword = search.value.trim().toLocaleLowerCase('id')
    if (keyword === '') return days.value
    return days.value.filter((day) =>
      [
        formatDate(day.startsAt, 'long'),
        ...day.rooms.map((room) => room.name),
        ...day.rooms.flatMap((room) =>
          room.supervisors.map((slot) => slot.name ?? ''),
        ),
      ].some((value) => value.toLocaleLowerCase('id').includes(keyword)),
    )
  })

  async function loadEvents() {
    loadingEvents.value = true
    error.value = null
    try {
      const result = await examEventService.loadAllEvents()
      if (!result.success) {
        error.value = result.error
        return
      }
      events.value = result.data
      eventsLoaded.value = true
    } finally {
      loadingEvents.value = false
    }
  }

  async function loadEventData(targetEventId: string | null) {
    if (targetEventId === null) {
      pack.value = null
      reports.value = []
      dataForEvent.value = null
      loadingData.value = false
      return
    }
    loadingData.value = true
    error.value = null
    dataForEvent.value = null
    reports.value = []
    try {
      const result = await examPrintService.loadPack(targetEventId)
      if (eventId.value !== targetEventId) return
      if (!result.success) {
        error.value = result.error
        pack.value = null
        return
      }
      pack.value = result.data
      dataForEvent.value = targetEventId
    } finally {
      if (eventId.value === targetEventId) loadingData.value = false
    }
  }

  async function loadReports(
    targetEventId: string | null = activeEvent.value?.id ?? null,
  ) {
    if (!targetEventId) {
      reports.value = []
      return []
    }
    const result = await examRoomService.loadReports(targetEventId)
    const loaded = result.success ? result.data : []
    if (targetEventId === activeEvent.value?.id) reports.value = loaded
    return loaded
  }

  return {
    eventsLoaded,
    pack,
    dataForEvent,
    loading,
    error,
    semesterId,
    status,
    search,
    page,
    pageSize,
    reports,
    eventId,
    activeEvent,
    filteredEvents,
    filteredDays,
    loadEvents,
    loadEventData,
    loadReports,
  }
}
