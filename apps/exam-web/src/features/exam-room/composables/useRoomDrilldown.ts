import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, onMounted, ref, watch, type ComputedRef } from 'vue'
import { useRoute } from 'vue-router'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { examEventService } from '@/features/exam-event/services/examEventService'
import type { ExamEvent } from '@/features/exam-event/types'
import {
  groupReports,
  newestFirst,
  startedDays,
} from '@/features/exam-shared/reportHierarchy'
import type { RoomReportSummary } from '../types'
import {
  DRILL_ALL,
  buildDrillBreadcrumbs,
  filterDrillDays,
  filterDrillEvents,
  filterDrillSubjects,
  formatDayLabel,
} from './roomDrilldownHelpers'

export { DRILL_ALL, formatDayLabel }

export function useRoomDrilldown<TLeaf extends string>(options: {
  enabled?: ComputedRef<boolean>
  leafLevel: TLeaf
  baseTitle: string
  baseHref: string
  eventHref: (id: string | null) => string
  goTo: (
    eventId: string | null,
    dayId?: string | null,
    subjectId?: string | null,
  ) => void
  fetchPeriodReports: (
    eventId: string | null,
  ) => Promise<
    | { success: true; data: RoomReportSummary[] }
    | { success: false; error: string }
  >
}) {
  const route = useRoute()
  const events = ref<ExamEvent[]>([])
  const eventsLoaded = ref(false)
  const eventsAvailable = ref(true)
  const reports = ref<RoomReportSummary[]>([])
  const reportsLoaded = ref(false)
  const loadingEvents = ref(false)
  const loadingReports = ref(false)
  const error = ref<string | null>(null)
  const semesterId = ref('')
  const eventStatusFilter = ref<typeof DRILL_ALL | ExamEvent['status']>(
    DRILL_ALL,
  )
  const search = ref('')
  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)

  const paramValue = (
    name: 'eventId' | 'dayId' | 'subjectId',
  ): string | null => {
    const raw = [route.params[name]].flat()[0]
    return raw || null
  }

  const eventId = computed(() => paramValue('eventId'))
  const dayId = computed(() => paramValue('dayId'))
  const subjectId = computed(() => paramValue('subjectId'))
  const activeEvent = computed(
    () => events.value.find((event) => event.id === eventId.value) ?? null,
  )
  const atEventList = computed(
    () => eventsAvailable.value && eventId.value === null,
  )
  const days = computed(() =>
    newestFirst(startedDays(groupReports(reports.value))),
  )
  const activeDay = computed(
    () => days.value.find((day) => day.id === dayId.value) ?? null,
  )
  const activeSubject = computed(
    () =>
      activeDay.value?.subjects.find((item) => item.id === subjectId.value) ??
      null,
  )

  const level = computed<'event' | 'day' | 'subject' | TLeaf>(() => {
    if (atEventList.value) return 'event'
    if (activeSubject.value !== null) return options.leafLevel
    if (activeDay.value !== null) return 'subject'
    return 'day'
  })

  const loading = computed(() =>
    level.value === 'event'
      ? loadingEvents.value
      : loadingEvents.value || loadingReports.value,
  )

  useBreadcrumbs(() =>
    buildDrillBreadcrumbs({
      baseTitle: options.baseTitle,
      baseHref: options.baseHref,
      eventHref: options.eventHref,
      eventId: eventId.value,
      activeEvent: activeEvent.value,
      activeDay: activeDay.value,
      activeSubject: activeSubject.value,
    }),
  )

  const pageTitle = computed(() => {
    if (activeSubject.value) return activeSubject.value.subjectName
    if (activeDay.value) return formatDayLabel(activeDay.value)
    if (activeEvent.value) return activeEvent.value.name
    return options.baseTitle
  })

  const backLabel = computed(() => {
    if (level.value === options.leafLevel) return 'Kembali ke daftar mapel'
    if (level.value === 'subject') return 'Kembali ke semua hari'
    return 'Kembali ke semua periode'
  })

  function goBack() {
    if (level.value === options.leafLevel)
      options.goTo(eventId.value, dayId.value)
    else if (level.value === 'subject') options.goTo(eventId.value)
    else options.goTo(null)
  }

  const filteredEvents = computed(() =>
    filterDrillEvents(
      events.value,
      semesterId.value,
      eventStatusFilter.value,
      search.value,
    ),
  )
  const filteredDays = computed(() => filterDrillDays(days.value, search.value))
  const filteredSubjects = computed(() =>
    filterDrillSubjects(activeDay.value?.subjects ?? [], search.value),
  )

  async function loadPeriodData(targetEventId: string | null) {
    loadingReports.value = true
    reportsLoaded.value = false
    const result = await options.fetchPeriodReports(targetEventId)
    loadingReports.value = false
    reportsLoaded.value = true
    reports.value = result.success ? result.data : []
    error.value = result.success ? null : result.error
  }

  async function loadEvents() {
    loadingEvents.value = true
    const result = await examEventService.loadAllEvents()
    loadingEvents.value = false
    events.value = result.success ? result.data : []
    eventsAvailable.value = result.success
    eventsLoaded.value = true
    if (result.success) {
      error.value = null
      if (eventId.value !== null) await loadPeriodData(eventId.value)
    } else {
      await loadPeriodData(eventId.value)
    }
  }

  watch(
    [search, semesterId, eventStatusFilter],
    () => {
      page.value = 1
    },
    { flush: 'sync' },
  )

  watch([loadingEvents, eventsLoaded, eventId, activeEvent], () => {
    if (!loadingEvents.value && eventsLoaded.value && eventsAvailable.value) {
      if (eventId.value !== null && activeEvent.value === null)
        options.goTo(null)
    }
  })

  watch(
    [loadingReports, reportsLoaded, dayId, subjectId, activeDay, activeSubject],
    () => {
      if (loadingReports.value || !reportsLoaded.value) return
      const targetEvent = eventId.value
      if (eventsAvailable.value && targetEvent === null) return
      if (dayId.value !== null && activeDay.value === null) {
        options.goTo(targetEvent)
      } else if (
        dayId.value !== null &&
        subjectId.value !== null &&
        activeSubject.value === null
      ) {
        options.goTo(targetEvent, dayId.value)
      }
    },
  )

  watch(eventId, (next) => {
    search.value = ''
    page.value = 1
    if (eventsLoaded.value && (next !== null || !eventsAvailable.value)) {
      void loadPeriodData(next)
    }
  })

  onMounted(() => {
    if (options.enabled && !options.enabled.value) return
    void loadEvents()
  })

  return {
    eventsAvailable,
    loading,
    error,
    semesterId,
    eventStatusFilter,
    search,
    page,
    pageSize,
    eventId,
    dayId,
    subjectId,
    activeSubject,
    level,
    pageTitle,
    backLabel,
    goBack,
    filteredEvents,
    filteredDays,
    filteredSubjects,
    loadEvents,
    loadPeriodData,
  }
}
