import { newPasswordSchema } from '@mts241alikhlash/platform/auth'
import { emailSchema } from '@mts241alikhlash/web-shared/utils/fields'
import { z } from 'zod'

export const signUpSchema = z
  .object({
    fullName: z
      .string()
      .trim()
      .min(1, 'Nama lengkap wajib diisi')
      .max(100, 'Maksimal 100 karakter'),
    email: emailSchema,
    password: newPasswordSchema,
    passwordConfirm: z.string().min(1, 'Konfirmasi kata sandi wajib diisi'),
    admissionType: z.enum(['NEW', 'TRANSFER'], {
      message: 'Jenis pendaftaran wajib dipilih',
    }),
    targetGradeId: z.string().min(1, 'Tingkat kelas wajib dipilih'),
  })
  .refine((data) => data.password === data.passwordConfirm, {
    path: ['passwordConfirm'],
    message: 'Konfirmasi kata sandi tidak cocok',
  })

export type SignUpFormValues = z.infer<typeof signUpSchema>
