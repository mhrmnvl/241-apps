import { compareGrades } from '@mts241alikhlash/web-shared/utils/grade'
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { usePackageSubjects } from '@/features/exam-shared/usePackageSubjects'
import { useRouteCategory } from '@/features/exam-shared/useRouteCategory'
import type { GradingSchedule } from '../types'
import {
  buildGradeNodes,
  buildSubjectNodes,
  type GradeNode,
  type GradingLevel,
  type SubjectNode,
} from '../utils/gradingTreeNodes'
import {
  useEventGradingSchedules,
  useGradingSchedules,
  type GradingEventOption,
} from './useGradingLists'

export type { GradeNode, GradingLevel, SubjectNode }

export function useGradingScheduleTree() {
  const route = useRoute()
  const router = useRouter()
  const { category, sectionPrefix } = useRouteCategory()
  const { subjectOf } = usePackageSubjects()
  const subjectName = (schedule: GradingSchedule) =>
    subjectOf(schedule.packageId ?? null, schedule.title)

  const semesterId = ref('')
  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)

  const isExam = computed(() => category.value !== 'NON_EXAM')
  const paged = useGradingSchedules(page, pageSize, category, semesterId)
  const byEvent = useEventGradingSchedules()
  if (isExam.value) void byEvent.refresh()

  const loading = computed(() =>
    isExam.value ? byEvent.loading.value : paged.loading.value,
  )
  const listError = computed(() =>
    isExam.value ? byEvent.listError.value : paged.listError.value,
  )
  const refresh = () => (isExam.value ? byEvent.refresh() : paged.refresh())

  watch(semesterId, () => (page.value = 1), { flush: 'sync' })

  const paramValue = (name: string): string | null => {
    const value = route.params[name]
    const raw = Array.isArray(value) ? value[0] : value
    return typeof raw === 'string' && raw !== '' ? raw : null
  }
  const eventParam = computed(() => paramValue('eventId'))
  const subjectParam = computed(() => paramValue('subjectId'))
  const gradeParam = computed(() => paramValue('gradeId'))

  const activeEvent = computed(
    () =>
      byEvent.events.value.find((item) => item.id === eventParam.value) ?? null,
  )
  const subjectNodes = computed<SubjectNode[]>(() =>
    activeEvent.value === null
      ? []
      : buildSubjectNodes(
          byEvent.schedulesOf(activeEvent.value.id),
          subjectName,
        ),
  )
  const activeSubject = computed(
    () =>
      subjectNodes.value.find((item) => item.id === subjectParam.value) ?? null,
  )
  const gradeNodes = computed<GradeNode[]>(() =>
    buildGradeNodes(activeSubject.value?.classes ?? []),
  )
  const activeGrade = computed(
    () => gradeNodes.value.find((item) => item.id === gradeParam.value) ?? null,
  )

  const level = computed<GradingLevel>(() => {
    if (!isExam.value) return 'flat'
    if (activeGrade.value) return 'class'
    if (activeSubject.value) return 'grade'
    if (activeEvent.value) return 'subject'
    return 'period'
  })

  const periodRows = computed<GradingEventOption[]>(() =>
    [...byEvent.events.value].sort((left, right) =>
      right.startsAt.localeCompare(left.startsAt),
    ),
  )
  const classRows = computed<GradingSchedule[]>(() =>
    [...(activeGrade.value?.classes ?? [])].sort((left, right) =>
      compareGrades(left.classroomName ?? null, right.classroomName ?? null),
    ),
  )

  const baseHref = computed(() => `${sectionPrefix.value}/grading`)

  function goTo(
    eventId: string | null,
    subjectId: string | null = null,
    gradeId: string | null = null,
  ) {
    if (eventId === null) {
      void router.push(baseHref.value)
      return
    }
    const subjectTail = subjectId === null ? '' : `/${subjectId}`
    const gradeTail =
      subjectId === null || gradeId === null ? '' : `/${gradeId}`
    void router.push(
      `${baseHref.value}/period/${eventId}${subjectTail}${gradeTail}`,
    )
  }

  function goBack() {
    if (level.value === 'class') goTo(eventParam.value, subjectParam.value)
    else if (level.value === 'grade') goTo(eventParam.value)
    else goTo(null)
  }

  const pageTitle = computed(() => {
    if (level.value === 'class') {
      return `${activeSubject.value?.subject ?? ''} · ${activeGrade.value?.grade ?? ''}`
    }
    if (level.value === 'grade') return activeSubject.value?.subject ?? ''
    if (level.value === 'subject') return activeEvent.value?.name ?? ''
    return isExam.value ? 'Penilaian Ujian' : 'Penilaian Non-ujian'
  })

  const backLabel = computed(() =>
    level.value === 'class'
      ? 'Kembali ke daftar tingkat'
      : level.value === 'grade'
        ? 'Kembali ke daftar mapel'
        : 'Kembali ke semua periode',
  )

  useBreadcrumbs(() => [
    { title: isExam.value ? 'Ujian' : 'Non-ujian', href: '#' },
    {
      title:
        pageTitle.value && level.value === 'period'
          ? pageTitle.value
          : isExam.value
            ? 'Penilaian Ujian'
            : 'Penilaian Non-ujian',
      href: baseHref.value,
    },
    ...(activeEvent.value
      ? [{ title: activeEvent.value.name, href: '#' }]
      : []),
    ...(activeSubject.value
      ? [{ title: activeSubject.value.subject, href: '#' }]
      : []),
    ...(activeGrade.value
      ? [{ title: activeGrade.value.grade, href: '#' }]
      : []),
  ])

  function openGradingSchedule(schedule: GradingSchedule) {
    void router.push({
      path: `${baseHref.value}/${schedule.id}`,
      query: {
        judul: subjectName(schedule),
        ...(isExam.value && eventParam.value
          ? { periode: eventParam.value }
          : {}),
        ...(isExam.value && subjectParam.value
          ? { mapel: subjectParam.value }
          : {}),
        ...(isExam.value && gradeParam.value
          ? { tingkat: gradeParam.value }
          : {}),
      },
    })
  }

  watch([eventParam, subjectParam], () => (page.value = 1))

  return {
    isExam,
    semesterId,
    page,
    pageSize,
    loading,
    listError,
    refresh,
    level,
    eventParam,
    subjectParam,
    byEvent,
    paged,
    periodRows,
    subjectNodes,
    gradeNodes,
    classRows,
    pageTitle,
    backLabel,
    subjectName,
    goTo,
    goBack,
    openGradingSchedule,
  }
}
