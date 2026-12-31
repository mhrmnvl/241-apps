import { formatDateRange } from '@mts241alikhlash/web-shared/utils/format'
import type { AcademicCalendarEntry } from '../types'
import { dottedTime } from './schoolTimes'

export function entryHours({
  startTime,
  endTime,
}: AcademicCalendarEntry): string {
  return [startTime, endTime]
    .flatMap((time) => (time ? dottedTime(time) : []))
    .join(' sampai ')
}

export function entryDates(entry: AcademicCalendarEntry): string {
  const dates = formatDateRange(entry.startDate, entry.endDate, 'long')
  return [dates, entryHours(entry)].filter(Boolean).join(', ')
}
