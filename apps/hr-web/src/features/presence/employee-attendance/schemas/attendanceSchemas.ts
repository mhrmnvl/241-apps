import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import { extractJakartaTime, toJakartaIso } from '@/shared/date'
import { DAY_STATUSES } from '../labels'
import type {
  CreateDailyPresenceInput,
  DailyPresenceItem,
  UpdateDailyPresenceInput,
} from '../types'

const TIME_PATTERN = /^([01]\d|2[0-3]):[0-5]\d$/

export const manualEntrySchema = z.object({
  userId: z.string().min(1, 'Pilih pegawai.'),
  date: z.string().min(1, 'Tanggal wajib diisi.'),
  status: z.enum(DAY_STATUSES),
  checkInAt: z
    .string()
    .regex(TIME_PATTERN, 'Format jam HH:MM.')
    .optional()
    .or(z.literal('')),
  checkOutAt: z
    .string()
    .regex(TIME_PATTERN, 'Format jam HH:MM.')
    .optional()
    .or(z.literal('')),
  reason: z
    .string()
    .trim()
    .min(3, 'Alasan minimal 3 karakter.')
    .max(255, 'Alasan maksimal 255 karakter.'),
})

export const correctionSchema = z.object({
  checkInAt: z
    .string()
    .regex(TIME_PATTERN, 'Format jam HH:MM.')
    .optional()
    .or(z.literal('')),
  checkOutAt: z
    .string()
    .regex(TIME_PATTERN, 'Format jam HH:MM.')
    .optional()
    .or(z.literal('')),
  status: z.enum(DAY_STATUSES),
  note: z.string().max(255, 'Catatan maksimal 255 karakter.').optional(),
  reason: z
    .string()
    .trim()
    .min(3, 'Alasan minimal 3 karakter.')
    .max(255, 'Alasan maksimal 255 karakter.'),
})

export const manualEntryTypedSchema = toTypedSchema(manualEntrySchema)
export const correctionTypedSchema = toTypedSchema(correctionSchema)

export type ManualEntryFormValues = z.infer<typeof manualEntrySchema>
export type CorrectionFormValues = z.infer<typeof correctionSchema>

export function defaultManualEntryValues(date: string): ManualEntryFormValues {
  return {
    userId: '',
    date,
    status: 'PRESENT',
    checkInAt: '',
    checkOutAt: '',
    reason: '',
  }
}

export function buildManualEntryPayload(
  values: ManualEntryFormValues,
): CreateDailyPresenceInput {
  return {
    userId: values.userId,
    subjectType: 'EMPLOYEE',
    date: values.date,
    status: values.status,
    reason: values.reason.trim(),
    ...(values.checkInAt
      ? { checkInAt: toJakartaIso(values.date, values.checkInAt) }
      : {}),
    ...(values.checkOutAt
      ? { checkOutAt: toJakartaIso(values.date, values.checkOutAt) }
      : {}),
  }
}

export function buildCorrectionPayload(
  original: DailyPresenceItem,
  values: CorrectionFormValues,
): UpdateDailyPresenceInput {
  const payload: UpdateDailyPresenceInput = {
    reason: values.reason.trim(),
  }
  const prevIn = extractJakartaTime(original.checkInAt)
  const prevOut = extractJakartaTime(original.checkOutAt)
  const nextIn = values.checkInAt?.trim() ?? ''
  const nextOut = values.checkOutAt?.trim() ?? ''

  if (nextIn !== prevIn) {
    payload.checkInAt = nextIn ? toJakartaIso(original.date, nextIn) : null
  }
  if (nextOut !== prevOut) {
    payload.checkOutAt = nextOut ? toJakartaIso(original.date, nextOut) : null
  }
  if (values.status !== original.status) {
    payload.status = values.status
  }
  const prevNote = original.note ?? ''
  const nextNote = values.note?.trim() ?? ''
  if (nextNote !== prevNote) {
    payload.note = nextNote || null
  }

  return payload
}

export function hasAttendanceAnomaly(
  day: Pick<DailyPresenceItem, 'checkInAt' | 'checkOutAt'>,
): boolean {
  return Boolean(day.checkInAt) !== Boolean(day.checkOutAt)
}

export function hasLeaveConflict(
  day: Pick<DailyPresenceItem, 'status' | 'checkInAt'>,
): boolean {
  return (
    (day.status === 'ON_LEAVE' || day.status === 'OFFICIAL_DUTY') &&
    day.checkInAt !== null &&
    day.checkInAt !== undefined
  )
}
