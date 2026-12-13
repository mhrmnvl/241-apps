import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import { isOperationalFund } from '../../shared/format'
import type { FundItem } from '../../shared/types'

export const cashTransferSchema = toTypedSchema(
  z
    .object({
      transferDate: z.string().min(1, 'Tanggal pindah kas wajib diisi'),
      fromCashAccountId: z.string().min(1, 'Akun kas asal wajib dipilih'),
      toCashAccountId: z.string().min(1, 'Akun kas tujuan wajib dipilih'),
      fundId: z.string().min(1, 'Pos dana wajib dipilih'),
      amount: z
        .number({ message: 'Nominal harus lebih dari 0' })
        .int('Nominal harus berupa bilangan bulat')
        .positive('Nominal harus lebih dari 0'),
      description: z
        .string()
        .trim()
        .min(1, 'Uraian pindah kas wajib diisi')
        .max(1000, 'Uraian maksimal 1000 karakter'),
    })
    .superRefine((value, ctx) => {
      if (
        value.fromCashAccountId &&
        value.toCashAccountId &&
        value.fromCashAccountId === value.toCashAccountId
      ) {
        ctx.addIssue({
          code: 'custom',
          path: ['toCashAccountId'],
          message: 'Akun kas tujuan harus berbeda dari akun kas asal',
        })
      }
    }),
)

export function createFundTransferSchema(
  getFundsById: () => ReadonlyMap<string, FundItem>,
) {
  return toTypedSchema(
    z
      .object({
        transferDate: z.string().min(1, 'Tanggal pindah pos wajib diisi'),
        cashAccountId: z.string().min(1, 'Akun kas wajib dipilih'),
        fromFundId: z.string().min(1, 'Pos asal wajib dipilih'),
        toFundId: z.string().min(1, 'Pos tujuan wajib dipilih'),
        amount: z
          .number({ message: 'Nominal harus lebih dari 0' })
          .int('Nominal harus berupa bilangan bulat')
          .positive('Nominal harus lebih dari 0'),
        description: z
          .string()
          .trim()
          .min(1, 'Uraian pindah pos wajib diisi')
          .max(1000, 'Uraian maksimal 1000 karakter'),
      })
      .superRefine((value, ctx) => {
        const fundsById = getFundsById()
        const fromFund = fundsById.get(value.fromFundId)
        if (fromFund && !isOperationalFund(fromFund)) {
          ctx.addIssue({
            code: 'custom',
            path: ['fromFundId'],
            message: 'Pos Tabungan tidak dapat dipilih pada pindah pos',
          })
        }
        const toFund = fundsById.get(value.toFundId)
        if (toFund && !isOperationalFund(toFund)) {
          ctx.addIssue({
            code: 'custom',
            path: ['toFundId'],
            message: 'Pos Tabungan tidak dapat dipilih pada pindah pos',
          })
        }
        if (
          value.fromFundId &&
          value.toFundId &&
          value.fromFundId === value.toFundId
        ) {
          ctx.addIssue({
            code: 'custom',
            path: ['toFundId'],
            message: 'Pos tujuan harus berbeda dari pos asal',
          })
        }
      }),
  )
}
