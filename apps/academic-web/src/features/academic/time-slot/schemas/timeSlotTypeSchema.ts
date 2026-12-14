import { z } from 'zod'
import type { CreateTimeSlotTypePayload, Day, TimeSlotType } from '../types'

function parseDuration(value: unknown): unknown {
  if (value === '' || value === null || value === undefined) return undefined
  if (typeof value === 'string') {
    const trimmed = value.trim()
    if (trimmed === '') return undefined
    const parsed = Number(trimmed)
    return Number.isNaN(parsed) ? value : parsed
  }
  return value
}

export const timeSlotTypeFormSchema = z.object({
  code: z
    .string({ error: 'Kode wajib diisi.' })
    .trim()
    .min(1, 'Kode wajib diisi.')
    .max(30, 'Kode maksimal 30 karakter.'),
  name: z
    .string({ error: 'Nama wajib diisi.' })
    .trim()
    .min(1, 'Nama wajib diisi.')
    .max(100, 'Nama maksimal 100 karakter.'),
  defaultDurationMinutes: z.preprocess(
    parseDuration,
    z
      .number({
        error: (issue) =>
          issue.input === undefined
            ? 'Durasi wajib diisi.'
            : 'Durasi harus berupa angka.',
      })
      .int('Durasi harus bilangan bulat.')
      .min(1, 'Durasi minimal 1 menit.')
      .max(600, 'Durasi maksimal 600 menit.'),
  ),
})

export type TimeSlotTypeFormValues = z.output<typeof timeSlotTypeFormSchema>

export function initialTimeSlotTypeFormValues(
  data?: TimeSlotType | null,
): TimeSlotTypeFormValues {
  return data
    ? {
        code: data.code,
        name: data.name,
        defaultDurationMinutes: data.defaultDurationMinutes,
      }
    : {
        code: '',
        name: '',
        defaultDurationMinutes: 40,
      }
}

export function toTimeSlotTypePayload(
  values: TimeSlotTypeFormValues,
  isLesson: boolean,
  days: Day[],
): CreateTimeSlotTypePayload {
  return {
    code: values.code.trim(),
    name: values.name.trim(),
    isLesson,
    days,
    defaultDurationMinutes: values.defaultDurationMinutes,
  }
}
