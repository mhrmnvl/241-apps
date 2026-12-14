import { computed, ref } from 'vue'
import { useRoute } from 'vue-router'
import { examEventService } from '@/features/exam-event/services/examEventService'
import type { ExamEvent } from '@/features/exam-event/types'
import { usePackageSubjects } from '@/features/exam-shared/usePackageSubjects'
import { examPrintService } from '../services/examPrintService'
import type { PrintPack, PrintSchedule } from '../types'
import {
  buildAttendanceDays,
  filterAttendanceDays,
  type AttendanceRoom,
} from '../utils/attendanceUnits'
import {
  filterPrintEvents,
  matchesKeyword,
  readRouteParam,
} from '../utils/printViewHelpers'

export async function fetchAttendanceBundle(targetEventId: string) {
  const packResult = await examPrintService.loadPack(targetEventId)
  if (!packResult.success) {
    return { success: false as const, error: packResult.error }
  }
  const [scheduleResult, classroomsResult] = await Promise.all([
    examPrintService.loadActivitySchedules(packResult.data.event),
    examPrintService.loadGradeClassrooms(),
  ])
  if (!scheduleResult.success) {
    return { success: false as const, error: scheduleResult.error }
  }
  if (!classroomsResult.success) {
    return { success: false as const, error: classroomsResult.error }
  }
  return {
    success: true as const,
    pack: packResult.data,
    schedules: scheduleResult.data,
    gradeClassrooms: classroomsResult.data,
  }
}

export function useStudentAttendanceData() {
  const route = useRoute()
  const { subjectOf } = usePackageSubjects()

  const events = ref<ExamEvent[]>([])
  const eventsLoaded = ref(false)
  const pack = ref<PrintPack | null>(null)
  const schedules = ref<PrintSchedule[]>([])
  const gradeClassrooms = ref<ReadonlyMap<string, readonly string[]>>(new Map())
  const dataLoaded = ref(false)
  const dataForEvent = ref<string | null>(null)
  const loadingEvents = ref(false)
  const loadingData = ref(false)
  const error = ref<string | null>(null)
  const semesterId = ref('')
  const status = ref('ALL')
  const search = ref('')

  const loading = computed(() => loadingEvents.value || loadingData.value)
  const eventId = computed(() => readRouteParam(route, 'eventId'))
  const dayId = computed(() => readRouteParam(route, 'dayId'))
  const subjectId = computed(() => readRouteParam(route, 'subjectId'))
  const activeEvent = computed(
    () => events.value.find((event) => event.id === eventId.value) ?? null,
  )
  const hasEventData = computed(
    () =>
      dataForEvent.value !== null &&
      dataForEvent.value === activeEvent.value?.id,
  )
  const allDays = computed(() =>
    pack.value === null
      ? []
      : buildAttendanceDays(
          pack.value,
          schedules.value,
          (item) => subjectOf(item.packageId ?? '', item.packageTitle ?? ''),
          gradeClassrooms.value,
        ),
  )
  const availableDays = computed(() =>
    hasEventData.value ? allDays.value : [],
  )
  const activeDay = computed(
    () => availableDays.value.find((day) => day.id === dayId.value) ?? null,
  )
  const activeSubject = computed(
    () =>
      activeDay.value?.subjects.find((item) => item.id === subjectId.value) ??
      null,
  )
  const filteredEvents = computed(() =>
    filterPrintEvents(
      events.value,
      semesterId.value,
      status.value,
      search.value,
    ),
  )
  const filteredDays = computed(() =>
    hasEventData.value ? filterAttendanceDays(allDays.value, search.value) : [],
  )
  const filteredSubjects = computed(() =>
    (activeDay.value?.subjects ?? []).filter(
      (item) =>
        matchesKeyword(item.subject, search.value) ||
        item.rooms.some(
          (room) =>
            matchesKeyword(room.roomCode, search.value) ||
            matchesKeyword(room.roomName, search.value),
        ),
    ),
  )
  const filteredRooms = computed(() =>
    (activeSubject.value?.rooms ?? []).filter(
      (room) =>
        matchesKeyword(room.roomCode, search.value) ||
        matchesKeyword(room.roomName, search.value) ||
        matchesKeyword(room.subject, search.value),
    ),
  )
  const printTargets = computed<AttendanceRoom[]>(() => {
    if (activeSubject.value) return activeSubject.value.rooms
    if (activeDay.value) {
      return activeDay.value.subjects.flatMap((item) => item.rooms)
    }
    if (activeEvent.value) {
      return allDays.value.flatMap((day) =>
        day.subjects.flatMap((item) => item.rooms),
      )
    }
    return []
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
      schedules.value = []
      gradeClassrooms.value = new Map()
      dataLoaded.value = false
      dataForEvent.value = null
      loadingData.value = false
      return
    }
    loadingData.value = true
    error.value = null
    dataLoaded.value = false
    dataForEvent.value = null
    try {
      const result = await fetchAttendanceBundle(targetEventId)
      if (eventId.value !== targetEventId) return
      if (!result.success) {
        error.value = result.error
        pack.value = null
        schedules.value = []
        gradeClassrooms.value = new Map()
        return
      }
      pack.value = result.pack
      schedules.value = result.schedules
      gradeClassrooms.value = result.gradeClassrooms
      dataForEvent.value = targetEventId
      dataLoaded.value = true
    } finally {
      if (eventId.value === targetEventId) loadingData.value = false
    }
  }

  return {
    subjectOf,
    eventsLoaded,
    pack,
    schedules,
    gradeClassrooms,
    dataLoaded,
    dataForEvent,
    loading,
    error,
    semesterId,
    status,
    search,
    eventId,
    dayId,
    subjectId,
    activeEvent,
    activeDay,
    activeSubject,
    filteredEvents,
    filteredDays,
    filteredSubjects,
    filteredRooms,
    printTargets,
    loadEvents,
    loadEventData,
  }
}
