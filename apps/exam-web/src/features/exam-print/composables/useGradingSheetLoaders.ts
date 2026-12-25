import { computed, ref, watch, type Ref } from 'vue'
import { examEventService } from '@/features/exam-event/services/examEventService'
import type { ExamEvent } from '@/features/exam-event/types'
import type { GradingSchedule } from '@/features/exam-grading/types'
import type { ExamCategory } from '@/features/exam-shared/examType'
import { useFailedLoads } from './useFailedLoads'
import {
  gradingSheetService,
  type SessionPerson,
} from '../services/gradingSheetService'

export function useGradingSheetLoaders(options: {
  category: Ref<ExamCategory | undefined>
  isExam: Ref<boolean>
  semesterId: Ref<string>
}) {
  const events = ref<ExamEvent[]>([])
  const eventsLoaded = ref(false)
  const schedulesLoaded = ref(false)
  const loadingEvents = ref(false)
  const loadingSchedules = ref(false)
  const loadedSchedules = ref<GradingSchedule[]>([])
  const people = ref<SessionPerson[]>([])
  const peopleLoading = ref(false)

  const { hasFailedLoad, markFailed, clearFailed, retryFailedLoads } =
    useFailedLoads()

  const loading = computed(() => loadingEvents.value || loadingSchedules.value)

  async function loadSchedules(): Promise<GradingSchedule[]> {
    loadingSchedules.value = true
    clearFailed('schedules')
    try {
      const loaded = await gradingSheetService.loadSchedules(
        options.category.value,
        options.isExam.value ? '' : options.semesterId.value,
      )
      loadedSchedules.value = loaded
      schedulesLoaded.value = true
      return loaded
    } catch {
      markFailed('schedules', () => void loadSchedules())
      loadedSchedules.value = []
      return []
    } finally {
      loadingSchedules.value = false
    }
  }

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

  function watchActiveClass(activeClass: Ref<GradingSchedule | null>) {
    async function loadPeople(klass: GradingSchedule | null) {
      people.value = []
      clearFailed('people')
      if (klass === null) return
      const isCurrent = () => activeClass.value?.id === klass.id
      peopleLoading.value = true
      try {
        const loaded = await gradingSheetService.loadPeople(klass)
        if (isCurrent()) people.value = loaded
      } catch {
        if (isCurrent()) markFailed('people', () => void loadPeople(klass))
      } finally {
        if (isCurrent()) peopleLoading.value = false
      }
    }

    watch(activeClass, loadPeople, { immediate: true })
  }

  return {
    events,
    eventsLoaded,
    schedulesLoaded,
    loadedSchedules,
    people,
    peopleLoading,
    loading,
    hasFailedLoad,
    retryFailedLoads,
    loadSchedules,
    loadEvents,
    watchActiveClass,
  }
}
