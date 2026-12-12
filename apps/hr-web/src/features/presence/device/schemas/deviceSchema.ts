import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'

export const registerDeviceSchema = z.object({
  name: z
    .string()
    .trim()
    .min(2, 'Nama gerbang minimal 2 karakter.')
    .max(100, 'Nama gerbang maksimal 100 karakter.'),
  location: z
    .string()
    .trim()
    .max(150, 'Lokasi maksimal 150 karakter.')
    .optional(),
})

export const registerDeviceTypedSchema = toTypedSchema(registerDeviceSchema)
