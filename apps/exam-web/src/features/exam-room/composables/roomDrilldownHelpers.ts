import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { eventStatusLabel, type ExamEvent } from '@/features/exam-event/types'
import { examTypeLabel } from '@/features/exam-schedule/types'
import type {
  DayGroup,
  SubjectGroup,
} from '@/features/exam-shared/reportHierarchy'

export const DRILL_ALL = 'ALL'

export const formatDayLabel = (day: DayGroup): string =>
  formatDate(day.startsAt, 'long')

export function filterDrillEvents(
  events: ExamEvent[],
  semesterId: string,
  statusFilter: typeof DRILL_ALL | ExamEvent['status'],
  search: string,
): ExamEvent[] {
  const keyword = search.trim().toLocaleLowerCase('id')
  return events.filter(
    (event) =>
      (!semesterId || event.semesterId === semesterId) &&
      (statusFilter === DRILL_ALL || event.status === statusFilter) &&
      (!keyword ||
        [
          event.name,
          examTypeLabel(event.type),
          eventStatusLabel(event.status),
        ].some((v) => v.toLocaleLowerCase('id').includes(keyword))),
  )
}

export function filterDrillDays(days: DayGroup[], search: string): DayGroup[] {
  const keyword = search.trim().toLocaleLowerCase('id')
  if (!keyword) return days
  return days.filter((day) =>
    formatDayLabel(day).toLocaleLowerCase('id').includes(keyword),
  )
}

export function filterDrillSubjects(
  subjects: SubjectGroup[],
  search: string,
): SubjectGroup[] {
  const keyword = search.trim().toLocaleLowerCase('id')
  if (!keyword) return subjects
  return subjects.filter((subject) =>
    subject.subjectName.toLocaleLowerCase('id').includes(keyword),
  )
}

export function buildDrillBreadcrumbs(options: {
  baseTitle: string
  baseHref: string
  eventHref: (id: string | null) => string
  eventId: string | null
  activeEvent: ExamEvent | null
  activeDay: DayGroup | null
  activeSubject: SubjectGroup | null
}) {
  return [
    { title: 'Ujian', href: '#' },
    { title: options.baseTitle, href: options.baseHref },
    ...(options.activeEvent
      ? [
          {
            title: options.activeEvent.name,
            href: options.eventHref(options.activeEvent.id),
          },
        ]
      : []),
    ...(options.activeDay
      ? [
          {
            title: formatDayLabel(options.activeDay),
            href: `${options.eventHref(options.activeEvent?.id ?? options.eventId)}/${encodeURIComponent(options.activeDay.id)}`,
          },
        ]
      : []),
    ...(options.activeSubject
      ? [{ title: options.activeSubject.subjectName, href: '#' }]
      : []),
  ]
}
