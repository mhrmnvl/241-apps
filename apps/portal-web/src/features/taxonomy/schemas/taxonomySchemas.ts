import { z } from 'zod'
import { toTypedSchema } from '@mts241alikhlash/ui/form'

export const categoryZodSchema = z.object({
  name: z
    .string()
    .trim()
    .min(1, 'Nama kategori wajib diisi.')
    .max(100, 'Maksimal 100 karakter.'),
  slug: z.string().trim().max(100, 'Maksimal 100 karakter.').default(''),
  description: z.string().trim().max(500, 'Maksimal 500 karakter.').default(''),
  displayOrder: z.coerce
    .number()
    .int('Harus berupa bilangan bulat.')
    .min(0, 'Urutan minimal 0.')
    .default(0),
  isActive: z.boolean().default(true),
})

export type CategoryFormValues = z.infer<typeof categoryZodSchema>
export const categoryFormSchema = toTypedSchema(categoryZodSchema)

export const tagZodSchema = z.object({
  name: z
    .string()
    .trim()
    .min(1, 'Nama tag wajib diisi.')
    .max(80, 'Maksimal 80 karakter.'),
})

export type TagFormValues = z.infer<typeof tagZodSchema>
export const tagFormSchema = toTypedSchema(tagZodSchema)
