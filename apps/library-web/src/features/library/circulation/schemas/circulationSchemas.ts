import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'

export const borrowDeskSchema = toTypedSchema(
  z.object({
    borrowerType: z.enum(['STUDENT', 'EMPLOYEE']),
    borrowerUserId: z.string().min(1, 'Peminjam wajib dipilih'),
    copyCode: z.string().trim().min(1, 'Kode eksemplar wajib diisi'),
    notes: z.string().max(500, 'Catatan maksimal 500 karakter'),
  }),
)

export const returnByCodeSchema = toTypedSchema(
  z.object({
    copyCode: z.string().trim().min(1, 'Kode eksemplar wajib diisi'),
    returnCondition: z.enum(['GOOD', 'DAMAGED']),
    damageFeeRupiah: z
      .number()
      .int()
      .min(0, 'Biaya minimal Rp0')
      .optional()
      .default(0),
    notes: z.string().max(500, 'Catatan maksimal 500 karakter'),
  }),
)

export const returnLoanSchema = toTypedSchema(
  z.object({
    returnCondition: z.enum(['GOOD', 'DAMAGED']),
    damageFeeRupiah: z
      .number()
      .int()
      .min(0, 'Biaya minimal Rp0')
      .optional()
      .default(0),
    notes: z.string().max(500, 'Catatan maksimal 500 karakter'),
  }),
)

export const markLostSchema = toTypedSchema(
  z.object({
    replacementAmountRupiah: z.number().int().min(0, 'Biaya minimal Rp0'),
    notes: z.string().max(500, 'Catatan maksimal 500 karakter'),
  }),
)
