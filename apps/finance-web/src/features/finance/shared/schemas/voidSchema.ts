import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'

export const voidReasonSchema = toTypedSchema(
  z.object({
    voidReason: z
      .string()
      .trim()
      .min(1, 'Alasan pembatalan wajib diisi')
      .max(500, 'Alasan pembatalan maksimal 500 karakter'),
    reversalDate: z.string().optional(),
  }),
)
