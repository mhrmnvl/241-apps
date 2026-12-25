import { ref, watch } from 'vue'
import { z } from 'zod'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/request-error'

export const passwordLength = (value: string) =>
  [...value.normalize('NFC')].length

export const newPasswordSchema = z
  .string()
  .refine(
    (value) => passwordLength(value) >= 12,
    'Kata sandi baru minimal 12 karakter.',
  )
  .refine(
    (value) => passwordLength(value) <= 128,
    'Kata sandi baru maksimal 128 karakter.',
  )

export function passwordError(error: unknown) {
  return error instanceof ServiceRequestError &&
    error.response.status === 400 &&
    error.code?.startsWith('PASSWORD_')
    ? error.message
    : ''
}

export function usePasswordVerdict(value: () => string) {
  const verdict = ref('')
  watch(value, () => {
    verdict.value = ''
  })
  return verdict
}

export const resetPasswordSchema = z
  .object({
    password: newPasswordSchema,
    confirmPassword: z.string().min(1, 'Konfirmasi kata sandi wajib diisi.'),
  })
  .refine((data) => data.password === data.confirmPassword, {
    message: 'Konfirmasi kata sandi tidak cocok.',
    path: ['confirmPassword'],
  })
