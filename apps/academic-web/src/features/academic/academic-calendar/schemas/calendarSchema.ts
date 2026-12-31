import { toTimeInput } from '@mts241alikhlash/web-shared/utils/format'
import { z } from 'zod'
import type {
  CalendarCreatePayload,
  CalendarEventData,
  CalendarUpdatePayload,
} from '../types'

const TIME_HHMM_RE = /^([01]\d|2[0-3]):[0-5]\d$/

const optionalTimeField = z
  .string()
  .trim()
  .default('')
  .refine((val) => val === '' || TIME_HHMM_RE.test(val), {
    message: 'Format jam harus HH:MM',
  })

export const calendarFormSchema = z
  .object({
    title: z
      .string({ error: 'Nama agenda harus diisi' })
      .trim()
      .min(1, 'Nama agenda harus diisi')
      .max(200, 'Nama agenda maksimal 200 karakter'),
    description: z.string().default(''),
    typeId: z
      .string({ error: 'Kategori harus dipilih' })
      .trim()
      .min(1, 'Kategori harus dipilih'),
    startDate: z
      .string({ error: 'Tanggal mulai harus diisi' })
      .trim()
      .min(1, 'Tanggal mulai harus diisi'),
    endDate: z
      .string({ error: 'Tanggal selesai harus diisi' })
      .trim()
      .min(1, 'Tanggal selesai harus diisi'),
    startTime: optionalTimeField,
    endTime: optionalTimeField,
    academicYearId: z.string().trim().default(''),
    isPublic: z.boolean().default(false),
  })
  .refine(
    (values) =>
      !values.startDate ||
      !values.endDate ||
      values.endDate >= values.startDate,
    {
      message: 'Tanggal selesai tidak boleh sebelum tanggal mulai',
      path: ['endDate'],
    },
  )
  .refine((values) => Boolean(values.startTime) === Boolean(values.endTime), {
    message: 'Isi jam mulai dan jam selesai, atau kosongkan keduanya',
    path: ['endTime'],
  })
  .refine(
    (values) =>
      !values.startTime || !values.endTime || values.endTime > values.startTime,
    {
      message: 'Jam selesai harus setelah jam mulai',
      path: ['endTime'],
    },
  )

export type CalendarFormValues = z.output<typeof calendarFormSchema>

export interface CalendarFormInitOptions {
  selectedDate?: string
  defaultAcademicYearId?: string
}

export function initialCalendarFormValues(
  event?: CalendarEventData | null,
  options?: CalendarFormInitOptions,
): CalendarFormValues {
  if (event) {
    return {
      title: event.title,
      description: event.description ?? '',
      typeId: event.typeId,
      startDate: event.startDate.slice(0, 10),
      endDate: event.endDate.slice(0, 10),
      startTime: toTimeInput(event.startTime),
      endTime: toTimeInput(event.endTime),
      academicYearId: event.academicYearId,
      isPublic: event.isPublic,
    }
  }
  const initialDate = options?.selectedDate?.slice(0, 10) ?? ''
  return {
    title: '',
    description: '',
    typeId: '',
    startDate: initialDate,
    endDate: initialDate,
    startTime: '',
    endTime: '',
    academicYearId: options?.defaultAcademicYearId ?? '',
    isPublic: false,
  }
}

export function toCreateCalendarPayload(
  values: CalendarFormValues,
  fallbackAcademicYearId: string,
): CalendarCreatePayload {
  const startTime = toTimeInput(values.startTime) || null
  const endTime = toTimeInput(values.endTime) || null
  return {
    academicYearId: values.academicYearId.trim() || fallbackAcademicYearId,
    title: values.title.trim(),
    typeId: values.typeId.trim(),
    startDate: values.startDate.slice(0, 10),
    endDate: values.endDate.slice(0, 10),
    startTime,
    endTime,
    description: values.description.trim() || null,
    isPublic: values.isPublic,
  }
}

export function toUpdateCalendarPayload(
  values: CalendarFormValues,
  isMarkChosen: boolean,
): CalendarUpdatePayload {
  const startTime = toTimeInput(values.startTime) || null
  const endTime = toTimeInput(values.endTime) || null
  const academicYearId = values.academicYearId.trim()
  return {
    title: values.title.trim(),
    typeId: values.typeId.trim(),
    startDate: values.startDate.slice(0, 10),
    endDate: values.endDate.slice(0, 10),
    startTime,
    endTime,
    description: values.description.trim() || null,
    ...(isMarkChosen ? { isPublic: values.isPublic } : {}),
    ...(academicYearId ? { academicYearId } : {}),
  }
}
