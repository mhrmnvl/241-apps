import { z } from 'zod'
import { toTypedSchema } from '@mts241alikhlash/ui/form'

export const pageZodSchema = z.object({
  title: z
    .string()
    .trim()
    .min(1, 'Judul halaman wajib diisi.')
    .max(255, 'Judul maksimal 255 karakter.'),
  slug: z.string().trim().max(120, 'Slug maksimal 120 karakter.').default(''),
  body: z.string().default(''),
  metaTitle: z.string().max(160, 'Maksimal 160 karakter.').default(''),
  metaDescription: z.string().max(320, 'Maksimal 320 karakter.').default(''),
})

export type PageFormValues = z.infer<typeof pageZodSchema>
export const pageFormSchema = toTypedSchema(pageZodSchema)

export const navItemZodSchema = z
  .object({
    label: z
      .string()
      .trim()
      .min(1, 'Label menu wajib diisi.')
      .max(80, 'Label maksimal 80 karakter.'),
    destination: z.enum(['route', 'page', 'external']).default('route'),
    routeKey: z.string().default('berita'),
    pageId: z.string().default(''),
    externalUrl: z.string().trim().default(''),
  })
  .superRefine((values, ctx) => {
    if (values.destination === 'page' && !values.pageId) {
      ctx.addIssue({
        code: 'custom',
        path: ['pageId'],
        message: 'Pilih halaman tujuan.',
      })
    }
    if (values.destination === 'route' && !values.routeKey) {
      ctx.addIssue({
        code: 'custom',
        path: ['routeKey'],
        message: 'Pilih daftar konten tujuan.',
      })
    }
    if (values.destination === 'external' && !values.externalUrl) {
      ctx.addIssue({
        code: 'custom',
        path: ['externalUrl'],
        message: 'Masukkan alamat tautan tujuan.',
      })
    }
  })

export type NavItemFormValues = z.infer<typeof navItemZodSchema>
export const navItemFormSchema = toTypedSchema(navItemZodSchema)
