import { newPasswordSchema } from '@mts241alikhlash/platform/auth'
import * as z from 'zod'

export const registerApplicantSchema = z
  .object({
    fullName: z
      .string()
      .trim()
      .min(1, 'Nama lengkap wajib diisi')
      .min(3, 'Nama lengkap minimal 3 karakter'),
    email: z
      .string()
      .trim()
      .min(1, 'Email wajib diisi')
      .email('Format email tidak valid'),
    phone: z.string().max(15, 'Nomor HP maksimal 15 karakter'),
    password: newPasswordSchema,
    passwordConfirm: z.string().min(1, 'Konfirmasi kata sandi wajib diisi'),
    waveId: z.string().min(1, 'Gelombang wajib dipilih'),
    admissionType: z.enum(['NEW', 'TRANSFER'], {
      message: 'Jenis pendaftaran wajib dipilih',
    }),
    targetGradeId: z.string().min(1, 'Tingkat kelas wajib dipilih'),
  })
  .refine((data) => data.password === data.passwordConfirm, {
    message: 'Konfirmasi kata sandi tidak cocok.',
    path: ['passwordConfirm'],
  })
