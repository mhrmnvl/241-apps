import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'

export const positionFormSchema = z.object({
  name: z
    .string()
    .trim()
    .min(1, 'Nama jabatan wajib diisi.')
    .max(100, 'Nama jabatan maksimal 100 karakter.'),
  categoryId: z.string().min(1, 'Kategori jabatan wajib dipilih.'),
  isActive: z.boolean().default(true),
})

export const positionFormTypedSchema = toTypedSchema(positionFormSchema)
