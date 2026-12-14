import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'

export const reopenPeriodSchema = toTypedSchema(
  z.object({
    reopenReason: z
      .string()
      .trim()
      .min(1, 'Alasan pembukaan kembali wajib diisi')
      .max(500, 'Alasan maksimal 500 karakter'),
  }),
)
