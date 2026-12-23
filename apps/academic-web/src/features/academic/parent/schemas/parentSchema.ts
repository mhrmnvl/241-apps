import { z } from 'zod'

export const parentFormSchema = z.object({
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
      nik: z
        .string()
        .trim()
        .regex(/^\d{16}$/, 'NIK harus tepat 16 digit angka.'),
      birthPlace: z
        .string()
        .trim()
        .min(1, 'Tempat lahir wajib diisi.')
        .max(100, 'Tempat lahir maksimal 100 karakter.'),
      birthDate: z.string().min(1, 'Tanggal lahir wajib diisi.'),
      phone: z
        .string()
        .trim()
        .max(15, 'No. telepon maksimal 15 karakter.')
        .optional()
        .or(z.literal('')),
      email: z
        .string()
        .trim()
        .email('Format email tidak valid.')
        .optional()
        .or(z.literal('')),
    })
    .optional(),
})

export type ParentFormValues = z.infer<typeof parentFormSchema>
