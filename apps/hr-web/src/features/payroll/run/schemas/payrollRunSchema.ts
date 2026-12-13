import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'

export const createPayrollRunSchema = z.object({
  year: z.coerce.number().int().min(2000).max(2100),
  month: z.coerce.number().int().min(1).max(12),
  kind: z.enum(['ORIGINAL', 'ADJUSTMENT']),
  note: z.string().trim().max(255, 'Catatan maksimal 255 karakter.').optional(),
})

export const createPayrollRunTypedSchema = toTypedSchema(createPayrollRunSchema)
