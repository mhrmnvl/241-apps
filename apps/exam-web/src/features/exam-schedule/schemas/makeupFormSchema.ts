import * as z from 'zod'
import { toTypedSchema } from '@mts241alikhlash/ui/form'
import { toInstant } from '../utils/instant'
import { validateSchedule } from '../utils/validateSchedule'

export function buildMakeupFormSchema(originalEndsAt: string) {
  return toTypedSchema(
    z
      .object({
        reason: z.string(),
        packageId: z.string().min(1, 'Paket wajib dipilih'),
        startDate: z.string().min(1, 'Tanggal mulai wajib diisi'),
        startTime: z.string().min(1, 'Jam mulai wajib diisi'),
        endDate: z.string().min(1, 'Tanggal selesai wajib diisi'),
        endTime: z.string().min(1, 'Jam selesai wajib diisi'),
        durationMinutes: z
          .number({ error: 'Durasi minimal 1 menit' })
          .int('Durasi minimal 1 menit')
          .min(1, 'Durasi minimal 1 menit')
          .max(1440, 'Durasi maksimal 1440 menit'),
      })
      .superRefine((value, ctx) => {
        if (
          !value.startDate ||
          !value.startTime ||
          !value.endDate ||
          !value.endTime
        ) {
          return
        }
        const problem = validateSchedule({
          startDate: value.startDate,
          startTime: value.startTime,
          endDate: value.endDate,
          endTime: value.endTime,
          durationMinutes: value.durationMinutes,
        })
        if (problem !== null) {
          ctx.addIssue({ code: 'custom', path: ['endTime'], message: problem })
          return
        }
        if (
          new Date(toInstant(value.startDate, value.startTime)).getTime() <
          new Date(originalEndsAt).getTime()
        ) {
          ctx.addIssue({
            code: 'custom',
            path: ['startTime'],
            message: 'Susulan harus dimulai setelah ujian utama berakhir',
          })
        }
      }),
  )
}
