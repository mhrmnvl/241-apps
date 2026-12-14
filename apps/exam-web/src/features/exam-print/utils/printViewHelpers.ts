import type { RouteLocationNormalizedLoaded } from 'vue-router'
import { eventStatusLabel, type ExamEvent } from '@/features/exam-event/types'
import { examTypeLabel } from '@/features/exam-schedule/types'

const eventDateFormat = new Intl.DateTimeFormat('id-ID', {
  timeZone: 'Asia/Jakarta',
  dateStyle: 'long',
})

export function formatEventDate(iso: string): string {
  return eventDateFormat.format(new Date(iso))
}

export function readRouteParam(
  route: RouteLocationNormalizedLoaded,
  name: string,
): string | null {
  const value = route.params[name]
  const raw = Array.isArray(value) ? value[0] : value
  return typeof raw === 'string' && raw !== '' ? raw : null
}

export function matchesKeyword(text: string, search: string): boolean {
  const needle = search.trim().toLowerCase()
  return needle === '' || text.toLowerCase().includes(needle)
}

export function filterPrintEvents(
  events: ExamEvent[],
  semesterId: string,
  status: string,
  search: string,
): ExamEvent[] {
  return events.filter(
    (event) =>
      (!semesterId || event.semesterId === semesterId) &&
      (status === 'ALL' || event.status === status) &&
      (matchesKeyword(event.name, search) ||
        matchesKeyword(examTypeLabel(event.type), search) ||
        matchesKeyword(eventStatusLabel(event.status), search)),
  )
}
