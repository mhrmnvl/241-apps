import {
  formatDate,
  formatMonthYear,
  formatRupiah,
  toDateInput,
} from '@mts241alikhlash/web-shared/utils/format'
import { describe, expect, it } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { computeDebitCreditTotals, formatPercent } from './format'
import { readOverBudget } from './overBudget'
import { computeTotalPages } from './pagination'

describe('finance shared formatters and over-budget reader', () => {
  it('computes pagination totalPages safely without meta.totalPages', () => {
    expect(computeTotalPages(0, 20)).toBe(1)
    expect(computeTotalPages(20, 20)).toBe(1)
    expect(computeTotalPages(21, 20)).toBe(2)
    expect(computeTotalPages(45, 0)).toBe(45)
  })

  it('formats Rupiah, percentages, months, dates, and debit/credit totals', () => {
    expect(formatRupiah(150000)).toContain('150.000')
    expect(formatRupiah(null)).toBe('-')
    expect(formatPercent(87.5)).toBe('87,5%')
    expect(formatPercent(null)).toBe('-')
    expect(formatMonthYear(2026, 12)).toBe('Desember 2026')
    expect(toDateInput('2026-12-12T00:00:00Z')).toBe('2026-12-12')
    expect(formatDate('2026-12-12')).toContain('2026')
    expect(
      computeDebitCreditTotals([
        { debit: 100000, credit: 0 },
        { debit: 0, credit: 100000 },
      ]),
    ).toEqual({ totalDebit: 100000, totalCredit: 100000, isBalanced: true })
  })

  it('reads the budget numbers from an over-budget refusal only', () => {
    const refusal = (code: string) =>
      new ServiceRequestError(409, {
        code,
        message: 'Over budget confirmation required',
        data: {
          planned: 5000000,
          realized: 4800000,
          projected: 5300000,
          overage: 300000,
        },
      })

    expect(readOverBudget(refusal('OVER_BUDGET_CONFIRMATION_REQUIRED'))).toEqual(
      {
        planned: 5000000,
        realized: 4800000,
        requested: 500000,
        projected: 5300000,
        overage: 300000,
      },
    )
    expect(readOverBudget(refusal('FUND_BALANCE_INSUFFICIENT'))).toBeNull()
  })
})
