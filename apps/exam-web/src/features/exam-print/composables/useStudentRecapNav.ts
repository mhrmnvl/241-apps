import { watch, type Ref } from 'vue'
import { useRouter } from 'vue-router'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import type { ExamEvent } from '@/features/exam-event/types'
import type { GradingSchedule } from '@/features/exam-grading/types'
import { provideCardHeader } from '@/features/exam-room/components/cardHeader'
import type { RecapSubjectNode } from '../components/studentRecapColumns'

export function useStudentRecapNav(options: {
  loading: Ref<boolean>
  eventsLoaded: Ref<boolean>
  schedulesLoaded: Ref<boolean>
  subjectsReady: Ref<boolean>
  eventId: Ref<string | null>
  subjectId: Ref<string | null>
  classId: Ref<string | null>
  activeEvent: Ref<ExamEvent | null>
  activeSubject: Ref<RecapSubjectNode | null>
  activeClass: Ref<GradingSchedule | null>
  search: Ref<string>
  semesterId: Ref<string>
  status: Ref<string>
  gradeFilter: Ref<string>
  page: Ref<number>
}) {
  const router = useRouter()

  function goTo(
    nextEventId: string | null,
    nextSubjectId?: string | null,
    nextClassId?: string | null,
  ) {
    const params: Record<string, string> = {}
    if (nextEventId !== null) params.eventId = nextEventId
    if (nextEventId !== null && nextSubjectId) params.subjectId = nextSubjectId
    if (nextEventId !== null && nextSubjectId && nextClassId) {
      params.classId = nextClassId
    }
    void router.push({ name: 'ExamPrintStudentRecap', params })
  }

  watch([options.eventId, options.subjectId, options.classId], () => {
    options.search.value = ''
    options.gradeFilter.value = 'ALL'
    options.page.value = 1
  })
  watch(
    [options.search, options.semesterId, options.status, options.gradeFilter],
    () => {
      options.page.value = 1
    },
  )
  watch(
    [
      options.loading,
      options.eventsLoaded,
      options.schedulesLoaded,
      options.subjectsReady,
      options.activeEvent,
      options.activeSubject,
      options.activeClass,
    ],
    () => {
      if (options.loading.value || !options.subjectsReady.value) return
      if (
        options.eventId.value !== null &&
        options.eventsLoaded.value &&
        options.activeEvent.value === null
      ) {
        goTo(null)
        return
      }
      if (
        options.subjectId.value !== null &&
        options.activeEvent.value !== null &&
        options.schedulesLoaded.value &&
        options.activeSubject.value === null
      ) {
        goTo(options.activeEvent.value.id)
        return
      }
      if (
        options.classId.value !== null &&
        options.activeEvent.value !== null &&
        options.activeSubject.value !== null &&
        options.schedulesLoaded.value &&
        options.activeClass.value === null
      ) {
        goTo(options.activeEvent.value.id, options.activeSubject.value.id)
      }
    },
  )

  useBreadcrumbs(() => [
    { title: 'Ujian', href: '#' },
    { title: 'Cetak Dokumen', href: '#' },
    {
      title: 'Rekap Soal Siswa',
      href: options.activeEvent.value ? '/exam/print/student-recap' : '#',
    },
    ...(options.activeEvent.value
      ? [
          {
            title: options.activeEvent.value.name,
            href: options.activeSubject.value
              ? `/exam/print/student-recap/${options.activeEvent.value.id}`
              : '#',
          },
        ]
      : []),
    ...(options.activeSubject.value
      ? [
          {
            title: options.activeSubject.value.subject,
            href: options.activeClass.value
              ? `/exam/print/student-recap/${options.activeEvent.value?.id}/${options.activeSubject.value.id}`
              : '#',
          },
        ]
      : []),
    ...(options.activeClass.value
      ? [
          {
            title: `Kelas ${options.activeClass.value.classroomName ?? '-'}`,
            href: '#',
          },
        ]
      : []),
  ])

  provideCardHeader(options.activeEvent)
  return { goTo }
}
