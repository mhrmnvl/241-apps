import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import { isOperationalFund } from '../../shared/format'
import type { FundItem } from '../../shared/types'

export {
  MAX_PROOF_SIZE_BYTES,
  validateProofFileSelection,
} from '../../shared/schemas/proofSchema'

export function createTransactionFormSchema(
  getFundsById: () => ReadonlyMap<string, FundItem>,
) {
  return toTypedSchema(
    z
      .object({
        direction: z.enum(['INFLOW', 'OUTFLOW']),
        transactionDate: z.string().min(1, 'Tanggal transaksi wajib diisi'),
        cashAccountId: z.string().min(1, 'Akun kas wajib dipilih'),
        fundId: z.string().min(1, 'Pos dana wajib dipilih'),
        categoryId: z.string().min(1, 'Kategori transaksi wajib dipilih'),
        amount: z
          .number({ message: 'Nominal harus lebih dari 0' })
          .int('Nominal harus berupa bilangan bulat')
          .positive('Nominal harus lebih dari 0'),
        counterparty: z
          .string()
          .max(150, 'Pihak terkait maksimal 150 karakter'),
        description: z
          .string()
          .trim()
          .min(1, 'Uraian transaksi wajib diisi')
          .max(1000, 'Uraian maksimal 1000 karakter'),
        submitImmediately: z.boolean(),
        approveImmediately: z.boolean(),
      })
      .superRefine((value, ctx) => {
        const fund = getFundsById().get(value.fundId)
        if (fund && !isOperationalFund(fund)) {
          ctx.addIssue({
            code: 'custom',
            path: ['fundId'],
            message: 'Pos Tabungan tidak dapat dipilih pada transaksi kas.',
          })
        }
      }),
  )
}

export const rejectTransactionSchema = toTypedSchema(
  z.object({
    rejectionReason: z
      .string()
      .trim()
      .min(1, 'Alasan penolakan wajib diisi')
      .max(500, 'Alasan penolakan maksimal 500 karakter'),
  }),
)
