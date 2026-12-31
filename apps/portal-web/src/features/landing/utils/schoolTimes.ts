import { WEEKDAY_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import type { ExtracurricularSchedule } from '../types'

export function weekdayName(dayOfWeek: number): string {
  return WEEKDAY_NAMES[dayOfWeek % 7] ?? ''
}

export function dottedTime(time: string): string {
  return time.replace(':', '.')
}

export function scheduleText({
  dayOfWeek,
  startTime,
  endTime,
  place,
}: ExtracurricularSchedule): string {
  const hours = `${dottedTime(startTime)} sampai ${dottedTime(endTime)}`
  return [weekdayName(dayOfWeek), hours, place].filter(Boolean).join(', ')
}
