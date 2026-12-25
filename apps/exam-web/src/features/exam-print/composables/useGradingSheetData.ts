import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { useRoute } from 'vue-router'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import type { GradingSchedule } from '@/features/exam-grading/types'
import { usePackageSubjects } from '@/features/exam-shared/usePackageSubjects'
import { useRouteCategory } from '@/features/exam-shared/useRouteCategory'
import {
  buildGradingDays,
  buildGradingGradeOptions,
  filterGradingClasses,
  GRADING_ALL,
  resolveGradingBackLabel,
  resolveGradingTargets,
  resolveGradingTitle,
  schedulesOfEvent,
} from '../utils/gradingSheetTree'
import {
  filterPrintEvents,
  matchesKeyword,
  readRouteParam,
} from '../utils/printViewHelpers'
import { useGradingSheetLoaders } from './useGradingSheetLoaders'
import { useGradingSheetNav } from './useGradingSheetNav'

export { GRADING_ALL, schedulesOfEvent }

export function useGradingSheetData() {
  const route = useRoute()
  const { subjectOf } = usePackageSubjects()
  const { category } = useRouteCategory()
  const isExam = computed(() => category.value !== 'NON_EXAM')

  const semesterId = ref('')
  const status = ref(GRADING_ALL)
  const search = ref('')
  const gradeFilter = ref(GRADING_ALL)
  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)

  const loaders = useGradingSheetLoaders({ category, isExam, semesterId })

  const eventId = computed(() =>
    isExam.value ? readRouteParam(route, 'eventId') : null,
  )
  const dayId = computed(() => readRouteParam(route, 'dayId'))
  const subjectId = computed(() => readRouteParam(route, 'subjectId'))
  const classId = computed(() => readRouteParam(route, 'classId'))

  const activeEvent = computed(() =>
    isExam.value
      ? (loaders.events.value.find((item) => item.id === eventId.value) ?? null)
      : null,
  )
  const schedules = computed(() => {
    if (!isExam.value) return loaders.loadedSchedules.value
    return activeEvent.value === null
      ? []
      : schedulesOfEvent(loaders.loadedSchedules.value, activeEvent.value)
  })
  const subjectName = (schedule: GradingSchedule) =>
    subjectOf(schedule.packageId ?? '', schedule.title)

  const days = computed(() => buildGradingDays(schedules.value, subjectName))
  const activeDay = computed(
    () => days.value.find((day) => day.id === dayId.value) ?? null,
  )
  const activeSubject = computed(
    () =>
      activeDay.value?.subjects.find((item) => item.id === subjectId.value) ??
      null,
  )
  const activeClass = computed(
    () =>
      activeSubject.value?.classes.find((item) => item.id === classId.value) ??
      null,
  )
  const atEventList = computed(() => isExam.value && activeEvent.value === null)
  const gradeOptions = computed(() =>
    buildGradingGradeOptions(activeSubject.value?.classes ?? []),
  )
  const filteredEvents = computed(() =>
    filterPrintEvents(
      loaders.events.value,
      semesterId.value,
      status.value,
      search.value,
    ),
  )
  const filteredDays = computed(() =>
    days.value.filter((day) =>
      matchesKeyword(formatDate(day.startsAt, 'weekdayLong'), search.value),
    ),
  )
  const filteredSubjects = computed(() =>
    (activeDay.value?.subjects ?? []).filter((item) =>
      matchesKeyword(item.subject, search.value),
    ),
  )
  const filteredClasses = computed(() =>
    filterGradingClasses(
      activeSubject.value?.classes ?? [],
      gradeFilter.value,
      search.value,
    ),
  )
  const filteredPeople = computed(() =>
    loaders.people.value.filter((row) =>
      matchesKeyword(
        `${row.studentName ?? ''} ${row.participantNumber ?? ''}`,
        search.value,
      ),
    ),
  )
  const pageTitle = computed(() =>
    resolveGradingTitle({
      activeEvent: activeEvent.value,
      activeDay: activeDay.value,
      activeSubject: activeSubject.value,
      activeClass: activeClass.value,
    }),
  )
  const backLabel = computed(() =>
    resolveGradingBackLabel({
      activeDay: activeDay.value,
      activeSubject: activeSubject.value,
      activeClass: activeClass.value,
    }),
  )
  const printLabel = computed(() =>
    activeSubject.value &&
    !activeClass.value &&
    gradeFilter.value !== GRADING_ALL
      ? `Cetak Tingkat ${gradeText(gradeFilter.value)}`
      : 'Cetak',
  )
  const printTargets = computed(() =>
    resolveGradingTargets({
      atEventList: atEventList.value,
      activeDay: activeDay.value,
      activeSubject: activeSubject.value,
      activeClass: activeClass.value,
      filteredClasses: filteredClasses.value,
      days: days.value,
    }),
  )

  loaders.watchActiveClass(activeClass)
  const nav = useGradingSheetNav({
    isExam,
    loading: loaders.loading,
    eventsLoaded: loaders.eventsLoaded,
    schedulesLoaded: loaders.schedulesLoaded,
    eventId,
    dayId,
    subjectId,
    classId,
    activeEvent,
    activeDay,
    activeSubject,
    activeClass,
    semesterId,
    status,
    search,
    gradeFilter,
    page,
    loadSchedules: loaders.loadSchedules,
  })

  if (isExam.value) void loaders.loadEvents()
  else void loaders.loadSchedules()

  return {
    isExam,
    schedulesLoaded: loaders.schedulesLoaded,
    loadedSchedules: loaders.loadedSchedules,
    semesterId,
    status,
    search,
    gradeFilter,
    page,
    pageSize,
    loading: loaders.loading,
    peopleLoading: loaders.peopleLoading,
    hasFailedLoad: loaders.hasFailedLoad,
    retryFailedLoads: loaders.retryFailedLoads,
    dayId,
    subjectId,
    activeEvent,
    activeDay,
    activeSubject,
    activeClass,
    atEventList,
    gradeOptions,
    filteredEvents,
    filteredDays,
    filteredSubjects,
    filteredClasses,
    filteredPeople,
    pageTitle,
    backLabel,
    printLabel,
    printTargets,
    subjectName,
    ...nav,
    loadSchedules: loaders.loadSchedules,
  }
}
