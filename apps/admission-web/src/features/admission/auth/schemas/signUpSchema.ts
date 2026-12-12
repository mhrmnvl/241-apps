import { z } from 'zod'

export const signUpSchema = z
  .object({
    fullName: z
      .string()
      .trim()
      .min(1, 'Nama lengkap wajib diisi')
      .max(100, 'Maksimal 100 karakter'),
    email: z.string().trim().email('Format email tidak valid'),
    password: z
      .string()
      .min(8, 'Kata sandi minimal 8 karakter')
      .max(72, 'Kata sandi maksimal 72 karakter'),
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
