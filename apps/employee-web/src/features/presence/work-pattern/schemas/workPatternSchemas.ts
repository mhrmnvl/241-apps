import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import type { WorkPatternDay } from '../types'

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

export const staffHolidaySchema = z.object({
  date: z.string().min(10, 'Pilih tanggal.'),
  name: z
    .string()
    .trim()
    .min(2, 'Keterangan minimal 2 karakter.')
    .max(150, 'Keterangan maksimal 150 karakter.'),
})

export const staffHolidayTypedSchema = toTypedSchema(staffHolidaySchema)
