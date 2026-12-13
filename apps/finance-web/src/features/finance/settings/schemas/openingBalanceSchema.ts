import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import { computeDebitCreditTotals } from '../../shared/format'
import type {
  AccountItem,
  FundItem,
  PostOpeningBalancePayload,
} from '../../shared/types'

export interface OpeningBalanceDraftLine {
  accountId: string
  fundId: string
  debit: number
  credit: number
  memo: string
}

export function computeOpeningBalanceTotals(
  lines: readonly Pick<OpeningBalanceDraftLine, 'debit' | 'credit'>[],
): { totalDebit: number; totalCredit: number; isBalanced: boolean } {
  return computeDebitCreditTotals(lines)
}

export function createEmptyOpeningLine(): OpeningBalanceDraftLine {
  return { accountId: '', fundId: '', debit: 0, credit: 0, memo: '' }
}

export function buildOpeningAccountOptions(accounts: readonly AccountItem[]) {
  return accounts
    .filter(
      (acc) =>
        acc.isActive &&
        acc.isPosting &&
        acc.code !== '3101' &&
        acc.code !== '3201',
    )
    .map((acc) => ({ value: acc.id, label: `${acc.code} - ${acc.name}` }))
}

export function buildOperationalFundOptions(funds: readonly FundItem[]) {
  return funds
    .filter(
      (fund) =>
        fund.isActive && fund.kind !== 'SAVINGS' && fund.code !== 'TABUNGAN',
    )
    .map((fund) => ({ value: fund.id, label: `${fund.code} - ${fund.name}` }))
}

export function toOpeningBalancePayload(form: {
  entryDate: string
  description: string
  lines: readonly OpeningBalanceDraftLine[]
}): PostOpeningBalancePayload {
  return {
    entryDate: form.entryDate,
    description: form.description.trim(),
    lines: form.lines.map((line) => ({
      accountId: line.accountId,
      fundId: line.fundId || null,
      debit: Number(line.debit) || 0,
      credit: Number(line.credit) || 0,
      memo: line.memo.trim() || null,
    })),
  }
}

export interface OpeningBalanceValidationContext {
  accountsById: ReadonlyMap<string, AccountItem>
  fundsById: ReadonlyMap<string, FundItem>
  cashCoaAccountIds: ReadonlySet<string>
}

export function createOpeningBalanceSchema(
  getContext: () => OpeningBalanceValidationContext,
) {
  return toTypedSchema(
    z
      .object({
        entryDate: z.string().min(1, 'Tanggal saldo awal wajib diisi'),
        description: z
          .string()
          .trim()
          .min(1, 'Keterangan saldo awal wajib diisi')
          .max(255, 'Keterangan maksimal 255 karakter'),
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
              memo: z.string().max(255, 'Catatan maksimal 255 karakter'),
            }),
          )
          .min(2, 'Saldo awal membutuhkan minimal 2 baris jurnal'),
      })
      .superRefine((value, ctx) => {
        const { accountsById, fundsById, cashCoaAccountIds } = getContext()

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

          const account = accountsById.get(line.accountId)
          if (account && (account.code === '3101' || account.code === '3201')) {
            ctx.addIssue({
              code: 'custom',
              path: ['lines', index, 'accountId'],
              message: 'Akun 3101/3201 dihitung otomatis oleh sistem',
            })
          }

          if (line.fundId) {
            const fund = fundsById.get(line.fundId)
            if (fund && (fund.kind === 'SAVINGS' || fund.code === 'TABUNGAN')) {
              ctx.addIssue({
                code: 'custom',
                path: ['lines', index, 'fundId'],
                message: 'Pos Tabungan tidak dapat dipilih pada saldo awal.',
              })
            }
          }

          if (cashCoaAccountIds.has(line.accountId) && !line.fundId) {
            ctx.addIssue({
              code: 'custom',
              path: ['lines', index, 'fundId'],
              message: 'Pos wajib dipilih untuk akun kas atau bank.',
            })
          }
        })

        const totals = computeOpeningBalanceTotals(value.lines)
        if (
          (totals.totalDebit > 0 || totals.totalCredit > 0) &&
          !totals.isBalanced
        ) {
          ctx.addIssue({
            code: 'custom',
            path: ['lines'],
            message: 'Total Debit harus sama dengan Total Kredit.',
          })
        }
      }),
  )
}
