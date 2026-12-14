import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import { computeDebitCreditTotals } from '../../shared/format'
import type {
  AccountItem,
  FundItem,
  PostManualJournalPayload,
} from '../../shared/types'

export interface ManualJournalDraftLine {
  accountId: string
  fundId: string
  debit: number
  credit: number
  memo: string
}

export interface ManualJournalValidationContext {
  cashCoaAccountIds: ReadonlySet<string>
}

export function createEmptyManualJournalLine(): ManualJournalDraftLine {
  return { accountId: '', fundId: '', debit: 0, credit: 0, memo: '' }
}

export function buildJournalAccountOptions(accounts: readonly AccountItem[]) {
  return accounts
    .filter((acc) => acc.isActive && acc.isPosting)
    .map((acc) => ({
      value: acc.id,
      label: `${acc.code} - ${acc.name}`,
    }))
}

export function buildJournalFundOptions(funds: readonly FundItem[]) {
  return funds
    .filter((fund) => fund.isActive)
    .map((fund) => ({
      value: fund.id,
      label: `${fund.code} - ${fund.name}`,
    }))
}

export function toManualJournalPayload(form: {
  entryDate: string
  description: string
  lines: readonly ManualJournalDraftLine[]
}): PostManualJournalPayload {
  return {
    entryDate: form.entryDate,
    description: form.description.trim(),
    lines: form.lines.map((line) => ({
      accountId: line.accountId,
      fundId: line.fundId || null,
      categoryId: null,
      debit: Number(line.debit) || 0,
      credit: Number(line.credit) || 0,
      memo: line.memo.trim() || null,
    })),
  }
}

export function createManualJournalSchema(
  getContext: () => ManualJournalValidationContext,
) {
  return toTypedSchema(
    z
      .object({
        entryDate: z.string().min(1, 'Tanggal jurnal wajib diisi'),
        description: z
          .string()
          .trim()
          .min(1, 'Uraian jurnal wajib diisi')
          .max(1000, 'Uraian jurnal maksimal 1000 karakter'),
        lines: z
          .array(
            z.object({
              accountId: z.string().min(1, 'Akun COA wajib dipilih'),
              fundId: z.string(),
              debit: z
                .number()
                .int('Debit harus berupa bilangan bulat')
                .min(0, 'Debit tidak boleh negatif'),
              credit: z
                .number()
                .int('Kredit harus berupa bilangan bulat')
                .min(0, 'Kredit tidak boleh negatif'),
              memo: z.string().max(500, 'Catatan maksimal 500 karakter'),
            }),
          )
          .min(2, 'Jurnal manual membutuhkan minimal 2 baris'),
      })
      .superRefine((value, ctx) => {
        const { cashCoaAccountIds } = getContext()

        value.lines.forEach((line, index) => {
          const debit = Number(line.debit) || 0
          const credit = Number(line.credit) || 0
          if (debit > 0 && credit > 0) {
            ctx.addIssue({
              code: 'custom',
              path: ['lines', index, 'credit'],
              message: 'Isi salah satu saja: Debit atau Kredit',
            })
          }
          if (debit <= 0 && credit <= 0) {
            ctx.addIssue({
              code: 'custom',
              path: ['lines', index, 'debit'],
              message: 'Nominal Debit atau Kredit harus lebih dari 0',
            })
          }
          if (cashCoaAccountIds.has(line.accountId) && !line.fundId) {
            ctx.addIssue({
              code: 'custom',
              path: ['lines', index, 'fundId'],
              message: 'Pos wajib dipilih untuk akun kas atau bank.',
            })
          }
        })

        const totals = computeDebitCreditTotals(value.lines)
        if (!totals.isBalanced) {
          ctx.addIssue({
            code: 'custom',
            path: ['lines'],
            message: 'Total Debit harus sama dengan Total Kredit.',
          })
        }
      }),
  )
}

export const reverseJournalSchema = toTypedSchema(
  z.object({
    reason: z
      .string()
      .trim()
      .min(1, 'Alasan pembalikan jurnal wajib diisi')
      .max(500, 'Alasan pembalikan maksimal 500 karakter'),
    reversalDate: z.string().optional(),
  }),
)
