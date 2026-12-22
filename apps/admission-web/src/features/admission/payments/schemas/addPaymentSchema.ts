import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import * as z from 'zod'

export const addPaymentSchema = z.object({
  applicationId: z.string().min(1, 'Pilih pendaftar'),
  bankAccountId: z.string().min(1, 'Pilih rekening tujuan transfer'),
  bankName: z.string().trim().min(1, 'Nama bank wajib diisi').max(100),
  senderAccountName: z
    .string()
    .trim()
    .min(1, 'Nama pengirim wajib diisi')
    .max(100),
  transferDate: z
    .string()
    .min(1, 'Tanggal transfer wajib diisi')
    .refine(
      (v) => v <= todayWib(),
      'Tanggal transfer tidak boleh melewati hari ini',
    ),
})
