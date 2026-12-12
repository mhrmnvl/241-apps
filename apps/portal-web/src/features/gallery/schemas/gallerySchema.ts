import { z } from 'zod'
import { toTypedSchema } from '@mts241alikhlash/ui/form'

export const albumZodSchema = z.object({
  title: z
    .string()
    .trim()
    .min(1, 'Judul album wajib diisi.')
    .max(255, 'Judul maksimal 255 karakter.'),
  eventDate: z
    .string()
    .regex(/^\d{4}-\d{2}-\d{2}$/, 'Tanggal kegiatan wajib diisi (YYYY-MM-DD).'),
  description: z
    .string()
    .max(1000, 'Deskripsi maksimal 1000 karakter.')
    .default(''),
})

export type AlbumFormValues = z.infer<typeof albumZodSchema>
export const albumFormSchema = toTypedSchema(albumZodSchema)
