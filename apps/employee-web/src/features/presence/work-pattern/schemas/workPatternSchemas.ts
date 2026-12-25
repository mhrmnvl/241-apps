import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import type { CalendarEntry } from '@/features/lookup/types'
import type { BulkNonWorkingDayItem, WorkPatternDay } from '../types'

export function defaultWeek(): WorkPatternDay[] {
  return [
    { weekday: 1, isWorkingDay: true, startTime: '07:00', endTime: '14:00' },
    { weekday: 2, isWorkingDay: true, startTime: '07:00', endTime: '14:00' },
    { weekday: 3, isWorkingDay: true, startTime: '07:00', endTime: '14:00' },
    { weekday: 4, isWorkingDay: true, startTime: '07:00', endTime: '14:00' },
    { weekday: 5, isWorkingDay: true, startTime: '07:00', endTime: '11:30' },
    { weekday: 6, isWorkingDay: true, startTime: '07:00', endTime: '14:00' },
    { weekday: 0, isWorkingDay: false, startTime: '07:00', endTime: '14:00' },
  ]
}

export function mergeWorkPatternDays(
  existing: readonly WorkPatternDay[],
): WorkPatternDay[] {
  const byWeekday = new Map(existing.map((d) => [d.weekday, d]))
  return defaultWeek().map((fallback) => {
    const found = byWeekday.get(fallback.weekday)
    if (!found) return fallback
    return {
      weekday: fallback.weekday,
      isWorkingDay: found.isWorkingDay,
      startTime: found.startTime || fallback.startTime,
      endTime: found.endTime || fallback.endTime,
    }
  })
}

export const assignWorkPatternSchema = z.object({
  userId: z.string().min(1, 'Pilih pegawai.'),
  workPatternId: z.string().min(1, 'Pilih pola kerja.'),
  effectiveFrom: z.string().min(10, 'Pilih tanggal mulai berlaku.'),
})

export const assignWorkPatternTypedSchema = toTypedSchema(
  assignWorkPatternSchema,
)

export function expandCalendarEntriesToDays(
  entries: CalendarEntry[],
): BulkNonWorkingDayItem[] {
  const result: BulkNonWorkingDayItem[] = []
  for (const entry of entries) {
    const start = new Date(`${entry.startDate.slice(0, 10)}T00:00:00Z`)
    const end = new Date(`${entry.endDate.slice(0, 10)}T00:00:00Z`)
    if (Number.isNaN(start.getTime()) || Number.isNaN(end.getTime())) continue
    const cursor = new Date(start)
    while (cursor <= end) {
      result.push({
        date: cursor.toISOString().slice(0, 10),
        name: entry.title,
        sourceCalendarId: entry.id,
      })
      cursor.setUTCDate(cursor.getUTCDate() + 1)
    }
  }
  return result
}
