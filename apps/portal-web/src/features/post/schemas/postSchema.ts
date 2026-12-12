import { z } from 'zod'
import { toTypedSchema } from '@mts241alikhlash/ui/form'

export const postDraftZodSchema = z.object({
  title: z
    .string()
    .trim()
    .min(1, 'Judul wajib diisi.')
    .max(255, 'Judul maksimal 255 karakter.'),
  summary: z.string().default(''),
  body: z.string().default(''),
  categoryId: z.string().default(''),
  tagsText: z.string().default(''),
  coverFileId: z.string().nullable().default(null),
  coverAltText: z.string().default(''),
  expiresAt: z.string().default(''),
  attachmentFileId: z.string().nullable().default(null),
  metaTitle: z.string().max(160, 'Maksimal 160 karakter.').default(''),
  metaDescription: z.string().max(320, 'Maksimal 320 karakter.').default(''),
})

export type PostFormValues = z.infer<typeof postDraftZodSchema>
export const postDraftFormSchema = toTypedSchema(postDraftZodSchema)

export function parseTagsCsv(raw: string): string[] {
  return raw
    .split(',')
    .map((item) => item.trim())
    .filter((item) => item.length > 0)
}
