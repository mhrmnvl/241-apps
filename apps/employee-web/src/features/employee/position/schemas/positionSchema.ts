import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import {
  isOfficialCode,
  NO_OFFICIAL_CODE,
  type OfficialCode,
} from '../constants'

export const positionFormSchema = z.object({
  name: z
    .string()
    .trim()
    .min(1, 'Nama jabatan wajib diisi.')
    .max(100, 'Nama jabatan maksimal 100 karakter.'),
  categoryId: z.string().min(1, 'Kategori jabatan wajib dipilih.'),
  code: z
    .union([
      z.literal(NO_OFFICIAL_CODE),
      z.custom<OfficialCode>(isOfficialCode),
    ])
    .default(NO_OFFICIAL_CODE),
  isActive: z.boolean().default(true),
})

export const positionFormTypedSchema = toTypedSchema(positionFormSchema)
