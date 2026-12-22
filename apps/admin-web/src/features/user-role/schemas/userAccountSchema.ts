import { newPasswordSchema } from '@mts241alikhlash/platform/auth'
import { z } from 'zod'

export const userAccountSchema = z
  .object({
    identifier: z
      .string()
      .trim()
      .min(3, 'Username minimal 3 karakter.')
      .max(50, 'Username maksimal 50 karakter.'),
    password: newPasswordSchema.optional().or(z.literal('')),
    confirmPassword: z.string().optional().or(z.literal('')),
  })
  .refine((v) => (v.password ?? '') === (v.confirmPassword ?? ''), {
    message: 'Konfirmasi password tidak cocok.',
    path: ['confirmPassword'],
  })

export type UserAccountFormValues = z.infer<typeof userAccountSchema>
