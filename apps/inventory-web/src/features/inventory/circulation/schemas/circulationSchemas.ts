import type { BadgeVariant } from '@mts241alikhlash/ui/badge'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import * as z from 'zod'
import { blankToUndefined } from '@/shared/format'
import type { InventoryStatus } from '../../reference-data/types'
import type { InventoryLoan, ReturnLoanInput } from '../types'

export const createLoanSchema = z.object({
  purpose: z
    .string()
    .trim()
    .min(1, 'Tujuan peminjaman wajib diisi.')
    .max(500, 'Tujuan peminjaman maksimal 500 karakter.'),
  expectedReturnDate: z
    .string()
    .min(1, 'Rencana tanggal pengembalian wajib diisi.')
    .refine(
      (value) => !value || value >= todayWib(),
      'Rencana tanggal pengembalian tidak boleh sebelum hari ini.',
    ),
})

export type CreateLoanFormValues = z.infer<typeof createLoanSchema>

export interface ReturnLoanDraftItem {
  unitId: string
  returnedConditionId: string
  notes: string
}

export type ReturnLoanBuildResult =
  { ok: true; payload: ReturnLoanInput } | { ok: false; error: string }

export function buildReturnLoanInput(
  items: readonly ReturnLoanDraftItem[],
): ReturnLoanBuildResult {
  if (items.length === 0) {
    return { ok: false, error: 'Tidak ada unit yang dikembalikan.' }
  }
  for (const item of items) {
    if (item.returnedConditionId.trim().length === 0) {
      return {
        ok: false,
        error: 'Pilih kondisi pengembalian untuk setiap unit.',
      }
    }
  }
  return {
    ok: true,
    payload: {
      items: items.map((item) => ({
        unitId: item.unitId,
        returnedConditionId: item.returnedConditionId,
        notes: blankToUndefined(item.notes),
      })),
    },
  }
}

export interface LoanStatusPresentation {
  label: string
  variant: BadgeVariant
  isReturnable: boolean
}

export function resolveLoanStatusBadge(
  loan: InventoryLoan,
  statuses: readonly InventoryStatus[],
): LoanStatusPresentation {
  const status =
    statuses.find((item) => item.id === loan.statusId) ?? loan.status ?? null
  if (!status) {
    return { label: '-', variant: 'outline', isReturnable: false }
  }

  const key = status.systemKey ?? status.code
  if (key === 'LOAN_APPROVED') {
    return { label: status.name, variant: 'success', isReturnable: true }
  }
  if (key === 'LOAN_PENDING') {
    return { label: status.name, variant: 'warning', isReturnable: false }
  }
  if (key === 'LOAN_REJECTED') {
    return { label: status.name, variant: 'destructive', isReturnable: false }
  }
  if (key === 'LOAN_CANCELLED') {
    return { label: status.name, variant: 'secondary', isReturnable: false }
  }
  return { label: status.name, variant: 'outline', isReturnable: false }
}
