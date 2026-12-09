import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'

export const policyFormSchema = toTypedSchema(
  z.object({
    maxActiveLoans: z.number().int().min(1, 'Kuota minimal 1 buku'),
    loanDurationDays: z.number().int().min(1, 'Durasi minimal 1 hari'),
    maxRenewals: z.number().int().min(0, 'Perpanjangan minimal 0'),
    renewalDurationDays: z
      .number()
      .int()
      .min(1, 'Durasi perpanjangan minimal 1 hari'),
    dailyFineRupiah: z.number().int().min(0, 'Tarif denda minimal Rp0'),
    blockBorrowOnOverdue: z.boolean(),
    blockBorrowOnUnpaidFine: z.boolean(),
  }),
)
