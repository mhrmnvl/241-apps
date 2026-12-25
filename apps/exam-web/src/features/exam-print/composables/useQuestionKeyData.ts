import { compareGrades } from '@mts241alikhlash/web-shared/utils/grade'
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref } from 'vue'
import { useRoute } from 'vue-router'
import { examEventService } from '@/features/exam-event/services/examEventService'
import type { ExamEvent } from '@/features/exam-event/types'
import type { QuestionKeySubjectGroup } from '../components/questionKeyColumns'
import {
  questionKeySheetService,
  type QuestionKeyTarget,
} from '../services/questionKeySheetService'
import { useFailedLoads } from './useFailedLoads'
import {
  filterPrintEvents,
  matchesKeyword,
  readRouteParam,
} from '../utils/printViewHelpers'

export function useQuestionKeyData() {
  const route = useRoute()
  const events = ref<ExamEvent[]>([])
  const eventsLoaded = ref(false)
  const targets = ref<QuestionKeyTarget[]>([])
  const targetsLoaded = ref(false)
  const targetsForEvent = ref<string | null>(null)
  const semesterId = ref('')
  const status = ref('ALL')
  const search = ref('')
  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const loadingEvents = ref(false)
  const loadingTargets = ref(false)
  const { hasFailedLoad, markFailed, clearFailed, retryFailedLoads } =
    useFailedLoads()

  const loading = computed(() => loadingEvents.value || loadingTargets.value)
  const eventId = computed(() => readRouteParam(route, 'eventId'))
  const subjectId = computed(() => readRouteParam(route, 'subjectId'))
  const activeEvent = computed(
    () => events.value.find((event) => event.id === eventId.value) ?? null,
  )

  const subjects = computed<QuestionKeySubjectGroup[]>(() => {
    const groups = new Map<string, QuestionKeySubjectGroup>()
    for (const target of targets.value) {
      const group = groups.get(target.subjectId) ?? {
        id: target.subjectId,
        subject: target.subjectName,
        grades: [],
      }
      group.grades.push(target)
      groups.set(target.subjectId, group)
    }
    return [...groups.values()]
      .map((group) => ({
        ...group,
        grades: [...group.grades].sort((left, right) =>
          compareGrades(left.gradeName, right.gradeName),
        ),
      }))
      .sort((left, right) => left.subject.localeCompare(right.subject, 'id'))
  })

  const activeSubject = computed(() =>
    targetsForEvent.value === activeEvent.value?.id
      ? (subjects.value.find((group) => group.id === subjectId.value) ?? null)
      : null,
  )

  const filteredEvents = computed(() =>
    filterPrintEvents(
      events.value,
      semesterId.value,
      status.value,
      search.value,
    ),
  )
  const filteredSubjects = computed(() =>
    subjects.value.filter((group) =>
      matchesKeyword(group.subject, search.value),
    ),
  )
  const filteredGrades = computed(() =>
    (activeSubject.value?.grades ?? []).filter((item) =>
      matchesKeyword(item.gradeName, search.value),
    ),
  )
  const pageTitle = computed(() => {
    if (activeSubject.value) return activeSubject.value.subject
    if (activeEvent.value) return activeEvent.value.name
    return 'Daftar Soal dan Kunci'
  })
  const printTargetsList = computed<QuestionKeyTarget[]>(() => {
    if (activeSubject.value) return activeSubject.value.grades
    if (activeEvent.value) return targets.value
    return []
  })

  async function loadEvents() {
    loadingEvents.value = true
    clearFailed('events')
    try {
      const result = await examEventService.loadAllEvents()
      if (!result.success) {
        markFailed('events', () => void loadEvents())
        return
      }
      events.value = result.data
      eventsLoaded.value = true
    } finally {
      loadingEvents.value = false
    }
  }

  async function loadTargets(targetEventId: string | null) {
    clearFailed('targets')
    if (targetEventId === null) {
      targets.value = []
      targetsLoaded.value = false
      targetsForEvent.value = null
      loadingTargets.value = false
      return
    }
    loadingTargets.value = true
    targetsLoaded.value = false
    targetsForEvent.value = null
    try {
      const loaded = await questionKeySheetService.loadTargets(targetEventId)
      if (eventId.value !== targetEventId) return
      targets.value = loaded
      targetsForEvent.value = targetEventId
      targetsLoaded.value = true
    } catch {
      if (eventId.value !== targetEventId) return
      targets.value = []
      markFailed('targets', () => void loadTargets(targetEventId))
    } finally {
      if (eventId.value === targetEventId) loadingTargets.value = false
    }
  }

  return {
    eventsLoaded,
    targets,
    targetsLoaded,
    targetsForEvent,
    semesterId,
    status,
    search,
    page,
    pageSize,
    loading,
    hasFailedLoad,
    retryFailedLoads,
    eventId,
    subjectId,
    activeEvent,
    activeSubject,
    filteredEvents,
    filteredSubjects,
    filteredGrades,
    pageTitle,
    printTargetsList,
    loadEvents,
    loadTargets,
  }
}
