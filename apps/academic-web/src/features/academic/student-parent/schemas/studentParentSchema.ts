import { z } from 'zod'

export const studentParentFormSchema = z.object({
  studentId: z.string().min(1, 'Siswa wajib dipilih.'),
  parentId: z.string().min(1, 'Orang tua wajib dipilih.'),
  relation: z.enum(['FATHER', 'MOTHER', 'GUARDIAN'], {
    message: 'Hubungan wajib dipilih.',
  }),
  isPrimary: z.boolean(),
})

export type StudentParentFormValues = z.infer<typeof studentParentFormSchema>
