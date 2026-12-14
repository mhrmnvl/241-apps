import { z } from 'zod'

const TIME_PATTERN = /^([01]\d|2[0-3]):[0-5]\d$/

export const extracurricularScheduleSchema = z
  .object({
    dayOfWeek: z.number().int().min(1).max(7),
    startTime: z.string().regex(TIME_PATTERN, 'Jam mulai tidak valid.'),
    endTime: z.string().regex(TIME_PATTERN, 'Jam selesai tidak valid.'),
    place: z.string().trim().max(100, 'Tempat maksimal 100 karakter.'),
  })
  .refine((s) => s.endTime > s.startTime, {
    message: 'Jam selesai harus setelah jam mulai.',
    path: ['endTime'],
  })

export const extracurricularFormSchema = z.object({
  name: z
    .string()
    .trim()
    .min(1, 'Nama ekstrakurikuler wajib diisi.')
    .max(100, 'Nama maksimal 100 karakter.'),
  supervisor: z.string(),
  description: z.string().trim().max(500, 'Deskripsi maksimal 500 karakter.'),
  schedules: z
    .array(extracurricularScheduleSchema)
    .max(14, 'Jadwal latihan maksimal 14.'),
})

export type ExtracurricularFormValues = z.infer<
  typeof extracurricularFormSchema
>
