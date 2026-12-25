import {
  optionalField,
  requiredField,
} from '@mts241alikhlash/web-shared/utils/fields'
import { z } from 'zod'

interface StoredContact {
  nik: string
  phone?: string | null
  email?: string | null
}

export const parentFormSchema = (
  stored: () => StoredContact | null | undefined = () => undefined,
) =>
  z.object({
    name: z
      .string()
      .trim()
      .min(1, 'Nama wajib diisi.')
      .max(100, 'Nama maksimal 100 karakter.'),
    occupationId: z.string().min(1, 'Pekerjaan wajib dipilih.'),
    income: z.union([
      z.literal(''),
      z.enum([
        'BELOW_500K',
        'BETWEEN_500K_1M',
        'BETWEEN_1M_2M',
        'BETWEEN_2M_3M',
        'ABOVE_3M',
      ]),
    ]),
    personal: z
      .object({
        nik: requiredField('nik', () => stored()?.nik),
        birthPlace: z
          .string()
          .trim()
          .min(1, 'Tempat lahir wajib diisi.')
          .max(100, 'Tempat lahir maksimal 100 karakter.'),
        birthDate: z.string().min(1, 'Tanggal lahir wajib diisi.'),
        phone: optionalField('phone', () => stored()?.phone),
        email: optionalField('email', () => stored()?.email),
      })
      .optional(),
  })

export type ParentFormValues = z.infer<ReturnType<typeof parentFormSchema>>
