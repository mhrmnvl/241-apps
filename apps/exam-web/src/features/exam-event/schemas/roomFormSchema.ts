import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'

export const roomFormSchema = toTypedSchema(
  z.object({
    name: z.string().trim().min(1, 'Nama ruangan wajib diisi'),
    code: z.string().trim().min(1, 'Kode ruangan wajib diisi'),
    building: z.string(),
    capacity: z
      .number({ error: 'Kapasitas minimal 1 kursi' })
      .int('Kapasitas minimal 1 kursi')
      .min(1, 'Kapasitas minimal 1 kursi'),
    technicianUserId: z.string(),
  }),
)
