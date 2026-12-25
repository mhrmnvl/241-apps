import { refusalSentence } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, type Ref } from 'vue'
import { useRoute } from 'vue-router'
import { examEventService } from '@/features/exam-event/services/examEventService'
import type { ExamEvent } from '@/features/exam-event/types'
import { buildPrintScopes } from '../components/printDocumentColumns'
import { PRINT_DOCUMENT_TITLES } from '../documents'
import { examPrintService } from '../services/examPrintService'
import type { PrintDocumentKey, PrintPack, PrintPackRoom } from '../types'
import {
  filterPrintEvents,
  matchesKeyword,
  readRouteParam,
} from '../utils/printViewHelpers'

export function usePrintDocumentData(doc: Ref<PrintDocumentKey>) {
  const route = useRoute()
  const definitionTitle = computed(() => PRINT_DOCUMENT_TITLES[doc.value])
  const kind = computed<'card' | 'seat'>(() =>
    doc.value === 'cards' ? 'card' : 'seat',
  )

  const events = ref<ExamEvent[]>([])
  const eventsLoaded = ref(false)
  const pack = ref<PrintPack | null>(null)
  const dataLoaded = ref(false)
  const dataForEvent = ref<string | null>(null)
  const loadingEvents = ref(false)
  const loadingData = ref(false)
  const error = ref<string | null>(null)
  const semesterId = ref('')
  const status = ref('ALL')
  const search = ref('')
  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)

  const loading = computed(() => loadingEvents.value || loadingData.value)
  const eventId = computed(() => readRouteParam(route, 'eventId'))
  const roomId = computed(() => readRouteParam(route, 'roomId'))
  const activeEvent = computed(
    () => events.value.find((event) => event.id === eventId.value) ?? null,
  )
  const hasEventData = computed(
    () =>
      dataForEvent.value !== null &&
      dataForEvent.value === activeEvent.value?.id,
  )
  const activePack = computed(() => (hasEventData.value ? pack.value : null))
  const rooms = computed<PrintPackRoom[]>(() =>
    [...(activePack.value?.rooms ?? [])].sort((left, right) =>
      left.code.localeCompare(right.code, 'id', { numeric: true }),
    ),
  )
  const activeRoom = computed(() =>
    hasEventData.value
      ? (rooms.value.find((room) => room.id === roomId.value) ?? null)
      : null,
  )
  const warnings = computed(() =>
    (activePack.value?.warnings ?? []).map(refusalSentence),
  )
  const credentialsHeld = computed(() =>
    (pack.value?.rooms ?? []).some((room) =>
      room.students.some((student) => student.credential != null),
    ),
  )
  const hasContent = computed(() =>
    activeRoom.value
      ? activeRoom.value.students.length > 0
      : rooms.value.some((room) => room.students.length > 0),
  )
  const filteredEvents = computed(() =>
    filterPrintEvents(
      events.value,
      semesterId.value,
      status.value,
      search.value,
    ),
  )
  const filteredRooms = computed(() =>
    rooms.value.filter(
      (room) =>
        matchesKeyword(room.code, search.value) ||
        matchesKeyword(room.name, search.value) ||
        matchesKeyword(room.building ?? '', search.value),
    ),
  )
  const scopes = computed(() => buildPrintScopes(rooms.value))
  const pageTitle = computed(() => {
    if (activeRoom.value) {
      return `${activeRoom.value.code} · ${activeRoom.value.name}`
    }
    if (activeEvent.value) return activeEvent.value.name
    return definitionTitle.value
  })
  const backLabel = computed(() =>
    activeRoom.value
      ? 'Kembali ke daftar ruangan'
      : 'Kembali ke daftar periode',
  )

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
      const result = await examPrintService.loadPack(targetEventId)
      if (eventId.value !== targetEventId) return
      if (!result.success) {
        error.value = result.error
        pack.value = null
        return
      }
      pack.value = result.data
      dataForEvent.value = targetEventId
      dataLoaded.value = true
    } finally {
      if (eventId.value === targetEventId) loadingData.value = false
    }
  }

  return {
    definitionTitle,
    kind,
    eventsLoaded,
    pack,
    dataLoaded,
    dataForEvent,
    loading,
    error,
    semesterId,
    status,
    search,
    page,
    pageSize,
    eventId,
    roomId,
    activeEvent,
    activePack,
    activeRoom,
    warnings,
    credentialsHeld,
    hasContent,
    filteredEvents,
    filteredRooms,
    scopes,
    pageTitle,
    backLabel,
    loadEvents,
    loadEventData,
  }
}
