import type { ComputedRef } from 'vue'
import * as z from 'zod'
import { toTypedSchema } from '@mts241alikhlash/ui/form'
import { categoryOf, type ExamType } from '@/features/exam-shared/examType'
import { validateSchedule } from '../utils/validateSchedule'

export function buildScheduleFormSchema(isEdit: ComputedRef<boolean>) {
  return toTypedSchema(
    z
      .object({
        eventId: z.string().optional(),
        type: z.string().min(1, 'Jenis wajib dipilih'),
        packageId: z.string(),
        classroomId: z.string(),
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
        if (!isEdit.value && value.packageId === '') {
          ctx.addIssue({
            code: 'custom',
            path: ['packageId'],
            message: 'Paket wajib dipilih',
          })
        }
        if (!isEdit.value && value.classroomId === '') {
          ctx.addIssue({
            code: 'custom',
            path: ['classroomId'],
            message: 'Kelas wajib dipilih',
          })
        }
        if (
          value.type !== '' &&
          categoryOf(value.type as ExamType) === 'EXAM' &&
          !value.eventId
        ) {
          ctx.addIssue({
            code: 'custom',
            path: ['eventId'],
            message: 'Periode ujian wajib dipilih',
          })
        }
        if (
          value.startDate &&
          value.startTime &&
          value.endDate &&
          value.endTime
        ) {
          const problem = validateSchedule({
            startDate: value.startDate,
            startTime: value.startTime,
            endDate: value.endDate,
            endTime: value.endTime,
            durationMinutes: value.durationMinutes,
          })
          if (problem !== null) {
            ctx.addIssue({
              code: 'custom',
              path: ['endTime'],
              message: problem,
            })
          }
        }
      }),
  )
}
