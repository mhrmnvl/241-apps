import * as z from 'zod'
import { toTypedSchema } from '@mts241alikhlash/ui/form'
import { categoryOf, type ExamType } from '@/features/exam-shared/examType'

const MAX_SCORE_MESSAGE = 'Nilai maksimal harus 1 sampai 1000'

const combine = (date: string, time: string): number =>
  new Date(`${date}T${time}`).getTime()

export const activityFormSchema = toTypedSchema(
  z
    .object({
      gradeId: z.string().min(1, 'Tingkat wajib dipilih'),
      classroomIds: z.array(z.string()),
      packageId: z.string().optional(),
      deliveryMode: z.string(),
      offlineKind: z.string().optional(),
      maxScore: z.number({ error: MAX_SCORE_MESSAGE }).optional(),
      autoStatus: z.boolean(),
      subjectId: z.string().min(1, 'Mata pelajaran wajib dipilih'),
      type: z.string().min(1, 'Jenis wajib dipilih'),
      eventId: z.string().optional(),
      presetName: z.string(),
      tokenMode: z.string().optional(),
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
      if (value.deliveryMode === 'OFFLINE') {
        if (!value.offlineKind) {
          ctx.addIssue({
            code: 'custom',
            path: ['offlineKind'],
            message: 'Tipe wajib dipilih',
          })
        }
        if (
          !Number.isInteger(value.maxScore) ||
          (value.maxScore ?? 0) < 1 ||
          (value.maxScore ?? 0) > 1000
        ) {
          ctx.addIssue({
            code: 'custom',
            path: ['maxScore'],
            message: MAX_SCORE_MESSAGE,
          })
        }
      }
      if (value.packageId && value.classroomIds.length === 0) {
        ctx.addIssue({
          code: 'custom',
          path: ['classroomIds'],
          message: 'Pilih minimal satu kelas',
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
        value.startDate !== '' &&
        value.startTime !== '' &&
        value.endDate !== '' &&
        value.endTime !== '' &&
        combine(value.endDate, value.endTime) <=
          combine(value.startDate, value.startTime)
      ) {
        ctx.addIssue({
          code: 'custom',
          path: ['endTime'],
          message: 'Waktu selesai harus setelah waktu mulai',
        })
      }
    }),
)
