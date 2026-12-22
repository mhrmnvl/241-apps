import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { watch, type Ref } from 'vue'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import type { ExamEvent } from '@/features/exam-event/types'
import { provideCardHeader } from '@/features/exam-room/components/cardHeader'
import type { AttendanceDay, AttendanceSubject } from '../utils/attendanceUnits'

export function useStudentAttendanceNav(options: {
  loading: Ref<boolean>
  eventsLoaded: Ref<boolean>
  dataLoaded: Ref<boolean>
  dataForEvent: Ref<string | null>
  eventId: Ref<string | null>
  dayId: Ref<string | null>
  subjectId: Ref<string | null>
  activeEvent: Ref<ExamEvent | null>
  activeDay: Ref<AttendanceDay | null>
  activeSubject: Ref<AttendanceSubject | null>
  search: Ref<string>
  semesterId: Ref<string>
  status: Ref<string>
  page: Ref<number>
  previewOpen: Ref<boolean>
  loadEventData: (targetEventId: string | null) => Promise<void>
  goTo: (
    nextEventId: string | null,
    nextDayId?: string | null,
    nextSubjectId?: string | null,
  ) => void
}) {
  watch(options.eventId, (next) => void options.loadEventData(next), {
    immediate: true,
  })
  watch(
    [options.search, options.semesterId, options.status],
    () => {
      options.page.value = 1
    },
    { flush: 'sync' },
  )
  watch([options.eventId, options.dayId, options.subjectId], () => {
    options.search.value = ''
    options.page.value = 1
    options.previewOpen.value = false
  })
  watch(
    [
      options.loading,
      options.eventsLoaded,
      options.dataLoaded,
      options.activeEvent,
      options.activeDay,
      options.activeSubject,
    ],
    () => {
      if (options.loading.value) return
      if (
        options.eventId.value !== null &&
        options.eventsLoaded.value &&
        options.activeEvent.value === null
      ) {
        options.goTo(null)
        return
      }
      if (
        options.activeEvent.value === null ||
        !options.dataLoaded.value ||
        options.dataForEvent.value !== options.activeEvent.value.id
      ) {
        return
      }
      if (options.dayId.value !== null && options.activeDay.value === null) {
        options.goTo(options.activeEvent.value.id)
      } else if (
        options.dayId.value !== null &&
        options.subjectId.value !== null &&
        options.activeSubject.value === null
      ) {
        options.goTo(options.activeEvent.value.id, options.dayId.value)
      }
    },
  )

  useBreadcrumbs(() => [
    { title: 'Ujian', href: '#' },
    { title: 'Cetak Dokumen', href: '#' },
    {
      title: 'Daftar Hadir Peserta',
      href: options.activeEvent.value ? '/exam/print/student-attendance' : '#',
    },
    ...(options.activeEvent.value
      ? [
          {
            title: options.activeEvent.value.name,
            href: options.activeDay.value
              ? `/exam/print/student-attendance/${options.activeEvent.value.id}`
              : '#',
          },
        ]
      : []),
    ...(options.activeDay.value && options.activeEvent.value
      ? [
          {
            title: formatDate(options.activeDay.value.startsAt, 'long'),
            href: options.activeSubject.value
              ? `/exam/print/student-attendance/${options.activeEvent.value.id}/${options.activeDay.value.id}`
              : '#',
          },
        ]
      : []),
    ...(options.activeSubject.value
      ? [{ title: options.activeSubject.value.subject, href: '#' }]
      : []),
  ])

  provideCardHeader(options.activeEvent)
}
