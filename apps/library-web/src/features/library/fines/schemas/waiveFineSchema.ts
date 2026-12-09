import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'

export const waiveFineSchema = toTypedSchema(
  z.object({
    reason: z
      .string()
      .trim()
      .min(1, 'Alasan pembebasan wajib diisi')
      .max(500, 'Alasan maksimal 500 karakter'),
  }),
)
