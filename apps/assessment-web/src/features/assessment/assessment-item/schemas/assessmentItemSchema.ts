import * as z from 'zod'

export const assessmentItemSchema = z.object({
  gradeId: z.string().min(1, 'Tingkat wajib dipilih.'),
  classroomId: z.string().min(1, 'Kelas wajib dipilih.'),
  subjectId: z.string().min(1, 'Mata pelajaran wajib dipilih.'),
  name: z
    .string()
    .min(1, 'Nama tugas wajib diisi.')
    .max(100, 'Nama tugas maksimal 100 karakter.'),
  type: z.enum(['DAILY', 'MIDTERM', 'FINAL', 'ASSIGNMENT', 'PRACTICAL']),
  weight: z.number().min(0, 'Bobot minimal 0.'),
  maxScore: z
    .number()
    .min(1, 'Skor maksimal minimal 1.')
    .max(100, 'Skor maksimal tidak boleh lebih dari 100.'),
  material: z
    .string()
    .max(500, 'Ringkasan materi maksimal 500 karakter.')
    .optional(),
  kktp: z
    .number({ error: 'KKTP harus berupa angka.' })
    .int('KKTP harus bilangan bulat.')
    .min(0, 'KKTP minimal 0.')
    .max(100, 'KKTP maksimal 100.')
    .nullable()
    .optional(),
  assessmentDate: z.string().optional(),
})

export type AssessmentItemFormValues = z.infer<typeof assessmentItemSchema>
