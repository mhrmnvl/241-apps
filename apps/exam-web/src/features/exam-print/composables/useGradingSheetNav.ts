import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { watch, type Ref } from 'vue'
import { useRouter } from 'vue-router'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import type { ExamEvent } from '@/features/exam-event/types'
import type { GradingSchedule } from '@/features/exam-grading/types'
import { provideCardHeader } from '@/features/exam-room/components/cardHeader'
import {
  GRADING_ALL,
  type GradingDayNode,
  type GradingSubjectNode,
} from '../utils/gradingSheetTree'

export function useGradingSheetNav(options: {
  isExam: Ref<boolean>
  loading: Ref<boolean>
  eventsLoaded: Ref<boolean>
  schedulesLoaded: Ref<boolean>
  eventId: Ref<string | null>
  dayId: Ref<string | null>
  subjectId: Ref<string | null>
  classId: Ref<string | null>
  activeEvent: Ref<ExamEvent | null>
  activeDay: Ref<GradingDayNode | null>
  activeSubject: Ref<GradingSubjectNode | null>
  activeClass: Ref<GradingSchedule | null>
  semesterId: Ref<string>
  status: Ref<string>
  search: Ref<string>
  gradeFilter: Ref<string>
  page: Ref<number>
  loadSchedules: () => Promise<GradingSchedule[]>
}) {
  const router = useRouter()

  function goTo(
    nextEventId: string | null,
    nextDayId: string | null = null,
    nextSubjectId: string | null = null,
    nextClassId: string | null = null,
  ) {
    const params: Record<string, string> = {}
    if (options.isExam.value) {
      if (nextEventId !== null) params.eventId = nextEventId
      if (nextEventId !== null && nextDayId !== null) params.dayId = nextDayId
      if (
        nextEventId !== null &&
        nextDayId !== null &&
        nextSubjectId !== null
      ) {
        params.subjectId = nextSubjectId
      }
      if (
        nextEventId !== null &&
        nextDayId !== null &&
        nextSubjectId !== null &&
        nextClassId !== null
      ) {
        params.classId = nextClassId
      }
    } else {
      if (nextDayId !== null) params.dayId = nextDayId
      if (nextDayId !== null && nextSubjectId !== null) {
        params.subjectId = nextSubjectId
      }
      if (
        nextDayId !== null &&
        nextSubjectId !== null &&
        nextClassId !== null
      ) {
        params.classId = nextClassId
      }
    }
    void router.push({
      name: options.isExam.value
        ? 'ExamPrintGradingSheet'
        : 'ClassworkPrintGradingSheet',
      params,
    })
  }

  function goBack() {
    const currentEventId = options.activeEvent.value?.id ?? null
    if (options.activeClass.value) {
      goTo(currentEventId, options.dayId.value, options.subjectId.value)
    } else if (options.activeSubject.value) {
      goTo(currentEventId, options.dayId.value)
    } else if (options.activeDay.value) {
      goTo(currentEventId)
    } else {
      goTo(null)
    }
  }

  watch(options.semesterId, () => {
    options.page.value = 1
    if (!options.isExam.value) void options.loadSchedules()
  })
  watch(
    options.eventId,
    (next) => {
      if (
        options.isExam.value &&
        next !== null &&
        !options.schedulesLoaded.value
      ) {
        void options.loadSchedules()
      }
    },
    { immediate: true },
  )
  watch(
    [options.eventId, options.dayId, options.subjectId, options.classId],
    () => {
      options.search.value = ''
      options.gradeFilter.value = GRADING_ALL
      options.page.value = 1
    },
  )
  watch(
    [options.gradeFilter, options.search, options.semesterId, options.status],
    () => {
      options.page.value = 1
    },
  )
  watch(
    [
      options.loading,
      options.eventsLoaded,
      options.schedulesLoaded,
      options.activeEvent,
      options.activeDay,
      options.activeSubject,
      options.activeClass,
    ],
    () => {
      if (options.loading.value) return
      if (
        options.isExam.value &&
        options.eventId.value !== null &&
        options.eventsLoaded.value &&
        options.activeEvent.value === null
      ) {
        goTo(null)
        return
      }
      if (options.isExam.value && options.activeEvent.value === null) return
      if (!options.schedulesLoaded.value) return
      const currentEventId = options.activeEvent.value?.id ?? null
      if (options.dayId.value !== null && options.activeDay.value === null) {
        goTo(currentEventId)
      } else if (
        options.dayId.value !== null &&
        options.subjectId.value !== null &&
        options.activeSubject.value === null
      ) {
        goTo(currentEventId, options.dayId.value)
      } else if (
        options.dayId.value !== null &&
        options.subjectId.value !== null &&
        options.classId.value !== null &&
        options.activeClass.value === null
      ) {
        goTo(currentEventId, options.dayId.value, options.subjectId.value)
      }
    },
  )

  useBreadcrumbs(() => [
    ...(options.isExam.value
      ? [
          { title: 'Ujian', href: '#' },
          { title: 'Cetak Dokumen', href: '#' },
        ]
      : [{ title: 'Non-ujian', href: '#' }]),
    {
      title: 'Lembar Pemeriksaan Uraian',
      href: options.isExam.value
        ? options.activeEvent.value
          ? '/exam/print/grading-sheet'
          : '#'
        : options.activeDay.value
          ? '/classwork/print/grading-sheet'
          : '#',
    },
    ...(options.isExam.value && options.activeEvent.value
      ? [
          {
            title: options.activeEvent.value.name,
            href: options.activeDay.value
              ? `/exam/print/grading-sheet/${options.activeEvent.value.id}`
              : '#',
          },
        ]
      : []),
    ...(options.activeDay.value
      ? [
          {
            title: formatDate(options.activeDay.value.startsAt, 'weekdayLong'),
            href: '#',
          },
        ]
      : []),
    ...(options.activeSubject.value
      ? [{ title: options.activeSubject.value.subject, href: '#' }]
      : []),
    ...(options.activeClass.value
      ? [
          {
            title: `Kelas ${options.activeClass.value.classroomName ?? ''}`,
            href: '#',
          },
        ]
      : []),
  ])

  provideCardHeader(options.activeEvent)
  return { goTo, goBack }
}
