import { z } from 'zod'

export const achievementFormSchema = z.object({
  enrollmentId: z.string().min(1, 'Siswa wajib dipilih'),
  name: z
    .string()
    .trim()
    .min(1, 'Nama prestasi wajib diisi')
    .max(150, 'Nama prestasi maksimal 150 karakter'),
  fieldId: z.string(),
  levelId: z.string(),
  rank: z.string().trim().max(50, 'Peringkat maksimal 50 karakter'),
  achievedOn: z.string(),
})

export type AchievementFormValues = z.infer<typeof achievementFormSchema>
