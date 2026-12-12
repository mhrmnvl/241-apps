import * as z from 'zod'

export const bankAccountSchema = z.object({
  bankName: z.string().trim().min(1, 'Nama bank wajib diisi').max(100),
  accountNumber: z
    .string()
    .refine((v) => /^\d{5,30}$/.test(v), 'Nomor rekening 5–30 digit angka'),
  accountHolder: z.string().trim().min(1, 'Atas nama wajib diisi').max(100),
  isActive: z.boolean(),
})
