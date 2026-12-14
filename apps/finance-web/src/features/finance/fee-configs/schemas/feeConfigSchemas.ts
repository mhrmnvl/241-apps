import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import { PAYER_KIND_VALUES } from '../../shared/config'
import { isOperationalFund } from '../../shared/format'
import type { FundItem } from '../../shared/types'

export interface FeePackageDraftItem {
  feeTypeId: string
  amount: number
}

export function createFeeTypeFormSchema(
  getFundsById: () => ReadonlyMap<string, FundItem>,
) {
  return toTypedSchema(
    z
      .object({
        code: z
          .string()
          .trim()
          .min(1, 'Kode jenis biaya wajib diisi')
          .max(50, 'Kode maksimal 50 karakter'),
        name: z
          .string()
          .trim()
          .min(1, 'Nama jenis biaya wajib diisi')
          .max(150, 'Nama maksimal 150 karakter'),
        fundId: z.string().min(1, 'Pos dana wajib dipilih'),
        categoryId: z.string().min(1, 'Kategori pemasukan wajib dipilih'),
        receivableCoaId: z.string().min(1, 'Akun piutang (Aset) wajib dipilih'),
        revenueCoaId: z.string().min(1, 'Akun pendapatan wajib dipilih'),
        billingCycle: z.enum(['MONTHLY', 'SEMESTER', 'ONE_TIME']),
        defaultAmount: z
          .number({ message: 'Tarif default tidak valid' })
          .int('Tarif default harus berupa bilangan bulat')
          .min(0, 'Tarif default minimal 0'),
        isActive: z.boolean(),
      })
      .superRefine((value, ctx) => {
        const fund = getFundsById().get(value.fundId)
        if (fund && !isOperationalFund(fund)) {
          ctx.addIssue({
            code: 'custom',
            path: ['fundId'],
            message: 'Pos Tabungan tidak dapat dipilih untuk jenis biaya.',
          })
        }
      }),
  )
}

export const feePackageFormSchema = toTypedSchema(
  z
    .object({
      code: z
        .string()
        .trim()
        .min(1, 'Kode paket wajib diisi')
        .max(50, 'Kode maksimal 50 karakter'),
      name: z
        .string()
        .trim()
        .min(1, 'Nama paket wajib diisi')
        .max(150, 'Nama maksimal 150 karakter'),
      description: z
        .string()
        .max(1000, 'Deskripsi maksimal 1000 karakter')
        .optional()
        .default(''),
      maxInstallmentSemesters: z
        .number({ message: 'Maksimal cicilan wajib diisi' })
        .int('Maksimal cicilan harus berupa bilangan bulat')
        .min(1, 'Maksimal cicilan minimal 1 semester'),
      isActive: z.boolean(),
      items: z
        .array(
          z.object({
            feeTypeId: z.string().min(1, 'Jenis biaya wajib dipilih'),
            amount: z
              .number({ message: 'Nominal harus lebih dari 0' })
              .int('Nominal harus berupa bilangan bulat')
              .positive('Nominal harus lebih dari 0'),
          }),
        )
        .min(1, 'Paket harus memiliki minimal 1 komponen biaya'),
    })
    .superRefine((value, ctx) => {
      const seen = new Set<string>()
      value.items.forEach((item, index) => {
        if (!item.feeTypeId) return
        if (seen.has(item.feeTypeId)) {
          ctx.addIssue({
            code: 'custom',
            path: ['items', index, 'feeTypeId'],
            message: 'Jenis biaya tidak boleh duplikat dalam satu paket.',
          })
          return
        }
        seen.add(item.feeTypeId)
      })
    }),
)

export const concessionZodSchema = z
  .object({
    payerKind: z.enum(PAYER_KIND_VALUES),
    userId: z.string().min(1, 'Santri atau pendaftar wajib dipilih'),
    feeTypeId: z.string().min(1, 'Jenis biaya wajib dipilih'),
    discountType: z.enum(['PERCENTAGE', 'FIXED_AMOUNT']),
    discountValue: z
      .number({ message: 'Nilai potongan harus lebih dari 0' })
      .int('Nilai potongan harus berupa bilangan bulat')
      .positive('Nilai potongan harus lebih dari 0'),
    effectiveFrom: z.string().min(1, 'Tanggal mulai berlaku wajib diisi'),
    effectiveTo: z.string().optional().default(''),
    reason: z
      .string()
      .trim()
      .min(1, 'Alasan keringanan wajib diisi')
      .max(1000, 'Alasan maksimal 1000 karakter'),
    isActive: z.boolean(),
  })
  .superRefine((value, ctx) => {
    if (value.discountType === 'PERCENTAGE' && value.discountValue > 100) {
      ctx.addIssue({
        code: 'custom',
        path: ['discountValue'],
        message: 'Persentase potongan maksimal 100%.',
      })
    }
    if (
      value.effectiveTo &&
      value.effectiveFrom &&
      value.effectiveTo < value.effectiveFrom
    ) {
      ctx.addIssue({
        code: 'custom',
        path: ['effectiveTo'],
        message: 'Tanggal berakhir harus pada atau setelah tanggal mulai.',
      })
    }
  })

export const concessionFormSchema = toTypedSchema(concessionZodSchema)
