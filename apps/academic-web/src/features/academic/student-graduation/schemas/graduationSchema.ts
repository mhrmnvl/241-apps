import { z } from 'zod'

export const studentGraduationFormSchema = z.object({
  studentId: z.string().min(1, 'Siswa wajib dipilih.'),
  academicYearId: z.string().min(1, 'Tahun ajaran wajib dipilih.'),
  graduationDate: z.string().optional().or(z.literal('')),
  certificateNo: z
    .string()
    .trim()
    .max(100, 'Maksimal 100 karakter.')
    .optional()
    .or(z.literal('')),
  note: z.string().trim().optional().or(z.literal('')),
})

export type StudentGraduationFormValues = z.infer<
  typeof studentGraduationFormSchema
>
