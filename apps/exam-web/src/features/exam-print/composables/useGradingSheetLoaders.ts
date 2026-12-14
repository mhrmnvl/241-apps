import { computed, ref, watch, type Ref } from 'vue'
import { toast } from 'vue-sonner'
import { examEventService } from '@/features/exam-event/services/examEventService'
import type { ExamEvent } from '@/features/exam-event/types'
import type { GradingSchedule } from '@/features/exam-grading/types'
import type { ExamCategory } from '@/features/exam-shared/examType'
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

  const loading = computed(() => loadingEvents.value || loadingSchedules.value)

  async function loadSchedules(): Promise<GradingSchedule[]> {
    loadingSchedules.value = true
    try {
      const loaded = await gradingSheetService.loadSchedules(
        options.category.value,
        options.isExam.value ? '' : options.semesterId.value,
      )
      loadedSchedules.value = loaded
      schedulesLoaded.value = true
      return loaded
    } catch {
      toast.error('Gagal memuat daftar ujian.')
      loadedSchedules.value = []
      return []
    } finally {
      loadingSchedules.value = false
    }
  }

  async function loadEvents() {
    loadingEvents.value = true
    try {
      const result = await examEventService.loadAllEvents()
      if (!result.success) {
        toast.error('Gagal memuat periode ujian.')
        return
      }
      events.value = result.data
      eventsLoaded.value = true
    } finally {
      loadingEvents.value = false
    }
  }

  function watchActiveClass(activeClass: Ref<GradingSchedule | null>) {
    watch(
      activeClass,
      async (klass) => {
        people.value = []
        if (klass === null) return
        peopleLoading.value = true
        try {
          people.value = await gradingSheetService.loadPeople(klass)
        } catch {
          toast.error('Gagal memuat daftar siswa.')
        } finally {
          peopleLoading.value = false
        }
      },
      { immediate: true },
    )
  }

  return {
    events,
    eventsLoaded,
    schedulesLoaded,
    loadedSchedules,
    people,
    peopleLoading,
    loading,
    loadSchedules,
    loadEvents,
    watchActiveClass,
  }
}
