import { describe, expect, it } from 'vitest'
import type { TypedSchema } from '@mts241alikhlash/ui/form'
import {
  createAdjustBillSchema,
  issueBillFormSchema,
} from '../../bills/schemas/billSchemas'
import {
  createFeeTypeFormSchema,
  feePackageFormSchema,
} from '../../fee-configs/schemas/feeConfigSchemas'
import { createManualJournalSchema } from '../../journals/schemas/journalSchema'
import { validatePaymentAllocations } from '../../payments/schemas/paymentSchema'
import {
  createWithdrawSavingsSchema,
  depositSavingsSchema,
} from '../../savings/schemas/savingsSchemas'
import { createOpeningBalanceSchema } from '../../settings/schemas/openingBalanceSchema'
import { createTransactionFormSchema } from '../../transactions/schemas/transactionSchema'
import {
  cashTransferSchema,
  createFundTransferSchema,
} from '../../transfers/schemas/transferSchema'

async function collectMessages<TInput, TOutput>(
  schema: TypedSchema<TInput, TOutput>,
  input: TInput,
): Promise<string[]> {
  const result = await schema.parse(input)
  return result.errors.flatMap((entry) => entry.errors)
}

describe('integer Rupiah amount validation across finance schemas', () => {
  it('rejects decimal debit/credit in openingBalanceSchema and manualJournalSchema', async () => {
    const opening = createOpeningBalanceSchema(() => ({
      accountsById: new Map(),
      fundsById: new Map(),
      cashCoaAccountIds: new Set(),
    }))
    const openingIssues = await collectMessages(opening, {
      entryDate: '2026-12-01',
      description: 'Saldo Awal',
      lines: [
        { accountId: 'a1', fundId: '', debit: 100.5, credit: 0, memo: '' },
        { accountId: 'a2', fundId: '', debit: 0, credit: 100.5, memo: '' },
      ],
    })
    expect(openingIssues.some((m) => /bilangan bulat/i.test(m))).toBe(true)

    const journal = createManualJournalSchema(() => ({
      cashCoaAccountIds: new Set(),
    }))
    const journalIssues = await collectMessages(journal, {
      entryDate: '2026-12-01',
      description: 'Penyesuaian',
      lines: [
        { accountId: 'a1', fundId: '', debit: 500.25, credit: 0, memo: '' },
        { accountId: 'a2', fundId: '', debit: 0, credit: 500.25, memo: '' },
      ],
    })
    expect(journalIssues.some((m) => /bilangan bulat/i.test(m))).toBe(true)
  })

  it('rejects decimal amounts in transaction, transfer, fee-config, bill, and savings schemas', async () => {
    const txSchema = createTransactionFormSchema(() => new Map())
    expect(
      (
        await collectMessages(txSchema, {
          direction: 'INFLOW',
          transactionDate: '2026-12-01',
          cashAccountId: 'ca1',
          fundId: 'f1',
          categoryId: 'cat1',
          amount: 15000.5,
          counterparty: '',
          description: 'Test',
          submitImmediately: false,
          approveImmediately: false,
        })
      ).some((m) => /bilangan bulat/i.test(m)),
    ).toBe(true)

    expect(
      (
        await collectMessages(cashTransferSchema, {
          transferDate: '2026-12-01',
          fromCashAccountId: 'ca1',
          toCashAccountId: 'ca2',
          fundId: 'f1',
          amount: 25000.75,
          description: 'Pindah kas',
        })
      ).some((m) => /bilangan bulat/i.test(m)),
    ).toBe(true)

    const fundTransfer = createFundTransferSchema(() => new Map())
    expect(
      (
        await collectMessages(fundTransfer, {
          transferDate: '2026-12-01',
          cashAccountId: 'ca1',
          fromFundId: 'f1',
          toFundId: 'f2',
          amount: 25000.75,
          description: 'Pindah pos',
        })
      ).some((m) => /bilangan bulat/i.test(m)),
    ).toBe(true)

    const feeType = createFeeTypeFormSchema(() => new Map())
    expect(
      (
        await collectMessages(feeType, {
          code: 'SPP',
          name: 'SPP Bulanan',
          fundId: 'f1',
          categoryId: 'c1',
          receivableCoaId: 'a1',
          revenueCoaId: 'a2',
          billingCycle: 'MONTHLY',
          defaultAmount: 100000.5,
          isActive: true,
        })
      ).some((m) => /bilangan bulat/i.test(m)),
    ).toBe(true)

    expect(
      (
        await collectMessages(feePackageFormSchema, {
          code: 'PKG1',
          name: 'Paket PPDB',
          description: '',
          maxInstallmentSemesters: 2,
          isActive: true,
          items: [{ feeTypeId: 'ft1', amount: 250000.5 }],
        })
      ).some((m) => /bilangan bulat/i.test(m)),
    ).toBe(true)

    expect(
      (
        await collectMessages(issueBillFormSchema, {
          payerKind: 'STUDENT',
          payerUserId: 'u1',
          mode: 'FEE_TYPE',
          feeTypeId: 'ft1',
          feePackageId: '',
          academicYearId: 'ay1',
          semesterId: '',
          periodMonth: 'NONE',
          periodYear: 2026,
          issueDate: '2026-12-01',
          dueDate: '',
          isOpeningBalance: false,
          amount: 150000.5,
          note: '',
        })
      ).some((m) => /bilangan bulat/i.test(m)),
    ).toBe(true)

    const adjustBill = createAdjustBillSchema(() => new Map())
    expect(
      (
        await collectMessages(adjustBill, {
          kind: 'WAIVER',
          itemId: 'item1',
          amount: 10000.25,
          adjustmentDate: '2026-12-01',
          reason: 'Keringanan',
        })
      ).some((m) => /bilangan bulat/i.test(m)),
    ).toBe(true)

    expect(
      (
        await collectMessages(depositSavingsSchema, {
          userId: 'u1',
          transactionDate: '2026-12-01',
          cashAccountId: 'ca1',
          amount: 50000.5,
          isOpeningBalance: false,
          note: '',
        })
      ).some((m) => /bilangan bulat/i.test(m)),
    ).toBe(true)

    const withdrawSavings = createWithdrawSavingsSchema(() => 100000)
    expect(
      (
        await collectMessages(withdrawSavings, {
          userId: 'u1',
          transactionDate: '2026-12-01',
          cashAccountId: 'ca1',
          amount: 50000.5,
          note: '',
        })
      ).some((m) => /bilangan bulat/i.test(m)),
    ).toBe(true)
  })

  it('rejects decimal allocation in validatePaymentAllocations', () => {
    const itemsById = new Map([
      [
        'item-1',
        {
          id: 'item-1',
          billId: 'bill-1',
          payerUserId: 'user-stu-1',
          feeTypeId: 'ft-1',
          fundId: 'fund-1',
          categoryId: 'cat-1',
          receivableCoaId: 'coa-1121',
          revenueCoaId: 'coa-4101',
          description: 'SPP Des',
          periodYear: 2026,
          periodMonth: 12,
          amount: 200000,
          waivedAmount: 0,
          writtenOffAmount: 0,
          paidAmount: 0,
          remainingAmount: 200000,
          isVoided: false,
          createdAt: '2026-12-01T00:00:00.000Z',
          updatedAt: '2026-12-01T00:00:00.000Z',
        },
      ],
    ])
    const result = validatePaymentAllocations({ 'item-1': 100000.5 }, itemsById)
    expect(result.valid).toBe(false)
    expect(result.itemErrors['item-1']).toMatch(/bilangan bulat/i)
  })
})
