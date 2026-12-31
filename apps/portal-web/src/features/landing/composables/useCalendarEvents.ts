import { toDateInput } from '@mts241alikhlash/web-shared/utils/format'
import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { usePublicAgendasQuery } from '@/features/agenda'
import type { AcademicCalendarEntry } from '../types'
import { entryHours } from '../utils/academicEntry'

interface CalendarEvent {
  key: string
  source: 'agenda' | 'academic'
  title: string
  detail: string
  href?: string
  from: string
  to: string
}

export function useCalendarEvents(
  entries: MaybeRefOrGetter<AcademicCalendarEntry[]>,
) {
  const upcoming = usePublicAgendasQuery({
    scope: 'upcoming',
    page: 1,
    limit: 20,
  })
  const past = usePublicAgendasQuery({ scope: 'past', page: 1, limit: 20 })

  const isFailed = computed(() => upcoming.isError.value || past.isError.value)
  const isLoading = computed(
    () => upcoming.isPending.value || past.isPending.value,
  )
  const isPartial = computed(() =>
    [upcoming, past].some(
      ({ data }) =>
        data.value && data.value.meta.total > data.value.data.length,
    ),
  )
  const events = computed<CalendarEvent[]>(() => [
    ...[
      ...(past.data.value?.data ?? []),
      ...(upcoming.data.value?.data ?? []),
    ].map((event) => ({
      key: event.id,
      source: 'agenda' as const,
      title: event.title,
      detail: event.location,
      href: `/agenda/${event.slug}`,
      from: toDateInput(event.startTime),
      to: toDateInput(event.endTime),
    })),
    ...toValue(entries).map((entry, place) => ({
      key: `academic-${place}`,
      source: 'academic' as const,
      title: entry.title,
      detail: [entry.typeName, entryHours(entry)].filter(Boolean).join(', '),
      from: entry.startDate,
      to: entry.endDate,
    })),
  ])

  function eventsOn(day: string) {
    return events.value.filter(({ from, to }) => from <= day && day <= to)
  }

  function retry() {
    void upcoming.refetch()
    void past.refetch()
  }

  return { isFailed, isLoading, isPartial, eventsOn, retry }
}
