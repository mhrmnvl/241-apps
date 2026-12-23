import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import { toast } from 'vue-sonner'
import { examEventService } from '@/features/exam-event/services/examEventService'
import type { ExamEvent } from '@/features/exam-event/types'
import type { GradingSchedule } from '@/features/exam-grading/types'
import { gradeOfClassroom } from '@/features/exam-shared/classroomName'
import { usePackageSubjects } from '@/features/exam-shared/usePackageSubjects'
import {
  gradingSheetService,
  type SessionPerson,
} from '../services/gradingSheetService'
import {
  filterPrintEvents,
  matchesKeyword,
  readRouteParam,
} from '../utils/printViewHelpers'
import {
  buildRecapGradeList,
  buildRecapSubjects,
  resolveRecapBackTarget,
  resolveRecapTitle,
} from '../utils/studentRecapTree'
import { useStudentRecapNav } from './useStudentRecapNav'

export function useStudentRecapData() {
  const route = useRoute()
  const { subjectOf, ready: subjectsReady } = usePackageSubjects()

  const events = ref<ExamEvent[]>([])
  const eventsLoaded = ref(false)
  const loadedSchedules = ref<GradingSchedule[]>([])
  const schedulesLoaded = ref(false)
  const people = ref<SessionPerson[]>([])
  const peopleLoaded = ref(false)
  const semesterId = ref('')
  const status = ref('ALL')
  const gradeFilter = ref('ALL')
  const search = ref('')
  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const loadingInit = ref(false)
  const loadingPeople = ref(false)

  const loading = computed(() => loadingInit.value || loadingPeople.value)
  const eventId = computed(() => readRouteParam(route, 'eventId'))
  const subjectId = computed(() => readRouteParam(route, 'subjectId'))
  const classId = computed(() => readRouteParam(route, 'classId'))
  const activeEvent = computed(
    () => events.value.find((event) => event.id === eventId.value) ?? null,
  )

  const subjectName = (schedule: GradingSchedule) =>
    subjectOf(schedule.packageId ?? '', schedule.title)

  const schedulesOfEvent = (event: ExamEvent): GradingSchedule[] =>
    loadedSchedules.value.filter(
      (item) =>
        item.kind !== 'MAKEUP' &&
        item.startsAt >= event.startsAt &&
        item.startsAt <= event.endsAt,
    )

  const eventSchedules = computed<GradingSchedule[]>(() =>
    activeEvent.value ? schedulesOfEvent(activeEvent.value) : [],
  )
  const subjects = computed(() =>
    buildRecapSubjects(eventSchedules.value, subjectName),
  )
  const activeSubject = computed(
    () => subjects.value.find((item) => item.id === subjectId.value) ?? null,
  )
  const activeClass = computed(
    () =>
      activeSubject.value?.classes.find((item) => item.id === classId.value) ??
      null,
  )
  const gradeOptions = computed(() =>
    buildRecapGradeList(activeSubject.value?.classes ?? []),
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
  const filteredSubjectClasses = computed<GradingSchedule[]>(() =>
    (activeSubject.value?.classes ?? []).filter(
      (item) =>
        (gradeFilter.value === 'ALL' ||
          gradeOfClassroom(item.classroomName ?? null) === gradeFilter.value) &&
        matchesKeyword(item.classroomName ?? '', search.value),
    ),
  )
  const filteredPeople = computed(() =>
    people.value.filter(
      (person) =>
        matchesKeyword(person.studentName ?? '', search.value) ||
        matchesKeyword(person.participantNumber ?? '', search.value),
    ),
  )
  const pageTitle = computed(() =>
    resolveRecapTitle({
      activeEvent: activeEvent.value,
      activeSubject: activeSubject.value,
      activeClass: activeClass.value,
    }),
  )
  const backTarget = computed(() =>
    resolveRecapBackTarget({
      activeEvent: activeEvent.value,
      activeSubject: activeSubject.value,
      activeClass: activeClass.value,
    }),
  )
  const printTargetsList = computed<GradingSchedule[]>(() => {
    if (activeClass.value) return [activeClass.value]
    if (activeSubject.value) return activeSubject.value.classes
    if (activeEvent.value) return eventSchedules.value
    return []
  })

  async function init() {
    loadingInit.value = true
    try {
      const [eventsResult, schedules] = await Promise.all([
        examEventService.loadAllEvents(),
        gradingSheetService.loadSchedules('EXAM', ''),
      ])
      if (!eventsResult.success) {
        toast.error('Gagal memuat periode ujian.')
      } else {
        events.value = eventsResult.data
        eventsLoaded.value = true
      }
      loadedSchedules.value = schedules
      schedulesLoaded.value = true
    } catch {
      toast.error('Gagal memuat data rekap soal siswa.')
    } finally {
      loadingInit.value = false
    }
  }

  watch(
    activeClass,
    async (klass) => {
      if (klass === null) {
        people.value = []
        peopleLoaded.value = false
        loadingPeople.value = false
        return
      }
      loadingPeople.value = true
      peopleLoaded.value = false
      try {
        const rows = await gradingSheetService.loadPeople(klass)
        if (activeClass.value?.id !== klass.id) return
        people.value = rows
        peopleLoaded.value = true
      } catch {
        if (activeClass.value?.id !== klass.id) return
        toast.error('Gagal memuat daftar siswa.')
        people.value = []
      } finally {
        if (activeClass.value?.id === klass.id) loadingPeople.value = false
      }
    },
    { immediate: true },
  )

  const { goTo } = useStudentRecapNav({
    loading,
    eventsLoaded,
    schedulesLoaded,
    subjectsReady,
    eventId,
    subjectId,
    classId,
    activeEvent,
    activeSubject,
    activeClass,
    search,
    semesterId,
    status,
    gradeFilter,
    page,
  })

  void init()

  return {
    people,
    peopleLoaded,
    semesterId,
    status,
    gradeFilter,
    search,
    page,
    pageSize,
    loading,
    activeEvent,
    activeSubject,
    activeClass,
    gradeOptions,
    filteredEvents,
    filteredSubjects,
    filteredSubjectClasses,
    filteredPeople,
    pageTitle,
    backTarget,
    printTargetsList,
    subjectName,
    schedulesOfEvent,
    goTo,
  }
}
