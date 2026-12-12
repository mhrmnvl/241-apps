import { z } from 'zod'

export const homepageSectionSchema = z.object({
  itemCount: z.union([z.number(), z.string()]).refine((value) => {
    const text = String(value).trim()
    if (!/^\d+$/.test(text)) return false
    const parsed = Number(text)
    return parsed >= 1 && parsed <= 12
  }, 'Jumlah item harus antara 1 sampai 12.'),
  isEnabled: z.boolean(),
})

export type HomepageSectionFormValues = z.infer<typeof homepageSectionSchema>
