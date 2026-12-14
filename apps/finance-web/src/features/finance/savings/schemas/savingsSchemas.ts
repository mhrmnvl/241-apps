import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'

export const depositSavingsSchema = toTypedSchema(
  z.object({
    userId: z.string().min(1, 'Santri wajib dipilih'),
    transactionDate: z.string().min(1, 'Tanggal transaksi wajib diisi'),
    cashAccountId: z.string().min(1, 'Akun kas wajib dipilih'),
    amount: z
      .number({ message: 'Nominal setoran harus lebih dari 0' })
      .int('Nominal setoran harus berupa bilangan bulat')
      .positive('Nominal setoran harus lebih dari 0'),
    isOpeningBalance: z.boolean(),
    note: z
      .string()
      .max(1000, 'Catatan maksimal 1000 karakter')
      .optional()
      .default(''),
  }),
)

export function createWithdrawSavingsSchema(
  getCurrentBalance: () => number | null,
) {
  return toTypedSchema(
    z
      .object({
        userId: z.string().min(1, 'Santri wajib dipilih'),
        transactionDate: z.string().min(1, 'Tanggal transaksi wajib diisi'),
        cashAccountId: z.string().min(1, 'Akun kas wajib dipilih'),
        amount: z
          .number({ message: 'Nominal penarikan harus lebih dari 0' })
          .int('Nominal penarikan harus berupa bilangan bulat')
          .positive('Nominal penarikan harus lebih dari 0'),
        note: z
          .string()
          .max(1000, 'Catatan maksimal 1000 karakter')
          .optional()
          .default(''),
      })
      .superRefine((value, ctx) => {
        const currentBalance = getCurrentBalance()
        if (currentBalance !== null && value.amount > currentBalance) {
          ctx.addIssue({
            code: 'custom',
            path: ['amount'],
            message: 'Nominal penarikan melebihi saldo tabungan santri',
          })
        }
      }),
  )
}
