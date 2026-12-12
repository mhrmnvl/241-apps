import { z } from 'zod'
import { toTypedSchema } from '@mts241alikhlash/ui/form'
import { toIsoFromLocalInput } from '@/shared/format'

export const agendaZodSchema = z
  .object({
    title: z
      .string()
      .trim()
      .min(1, 'Judul agenda wajib diisi.')
      .max(255, 'Judul maksimal 255 karakter.'),
    startTime: z.string().min(1, 'Waktu mulai wajib diisi.'),
    endTime: z.string().min(1, 'Waktu selesai wajib diisi.'),
    location: z
      .string()
      .trim()
      .min(1, 'Lokasi wajib diisi.')
      .max(255, 'Lokasi maksimal 255 karakter.'),
    description: z.string().default(''),
  })
  .superRefine((values, ctx) => {
    const startIso = toIsoFromLocalInput(values.startTime)
    const endIso = toIsoFromLocalInput(values.endTime)
    if (!startIso || !endIso) return
    if (new Date(endIso).getTime() <= new Date(startIso).getTime()) {
      ctx.addIssue({
        code: 'custom',
        path: ['endTime'],
        message: 'Waktu selesai harus setelah waktu mulai.',
      })
    }
  })

export type AgendaFormValues = z.infer<typeof agendaZodSchema>
export const agendaFormSchema = toTypedSchema(agendaZodSchema)
