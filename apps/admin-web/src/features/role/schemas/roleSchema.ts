import { z } from 'zod'

export const roleFormSchema = z.object({
  name: z
    .string()
    .trim()
    .min(1, 'Nama role wajib diisi.')
    .max(100, 'Nama role maksimal 100 karakter.'),
  code: z
    .string()
    .trim()
    .min(1, 'Kode role wajib diisi.')
    .max(50, 'Kode role maksimal 50 karakter.'),
  description: z
    .string()
    .max(255, 'Deskripsi maksimal 255 karakter.')
    .optional()
    .or(z.literal('')),
})

export type RoleFormValues = z.infer<typeof roleFormSchema>
