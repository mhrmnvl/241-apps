import {
  formatDate,
  formatMonthYear,
  formatRupiah,
  toDateInput,
} from '@mts241alikhlash/web-shared/utils/format'
import { describe, expect, it } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import {
  extractFinanceError,
  extractFinanceErrorCode,
  extractOverBudgetDetails,
} from './errorFormat'
import { computeDebitCreditTotals, formatPercent } from './format'
import { computeTotalPages } from './pagination'

describe('finance shared formatters and error parsers', () => {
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

  it('parses Rust Indonesian OVER_BUDGET_CONFIRMATION_REQUIRED error messages', () => {
    const rustError = new ServiceRequestError(409, {
      code: 'OVER_BUDGET_CONFIRMATION_REQUIRED',
      message:
        'Pengeluaran melebihi batas anggaran RAPBM (rencana: 5000000, realisasi: 4800000, proyeksi: 5300000, selisih: 300000). Konfirmasi dengan confirmOverBudget: true untuk melanjutkan.',
    })

    expect(extractFinanceErrorCode(rustError)).toBe(
      'OVER_BUDGET_CONFIRMATION_REQUIRED',
    )
    expect(extractOverBudgetDetails(rustError, 500000)).toEqual({
      planned: 5000000,
      realized: 4800000,
      requested: 500000,
      projected: 5300000,
      overage: 300000,
      fundName: undefined,
      categoryName: undefined,
    })
  })

  it('parses English over-budget details and maps known finance error codes', () => {
    const legacyError = {
      response: {
        data: {
          code: 'INSUFFICIENT_BALANCE',
          message: 'planned: 1000000, realized: 900000, requested: 250000',
        },
      },
    }
    expect(extractOverBudgetDetails(legacyError)).toEqual({
      planned: 1000000,
      realized: 900000,
      requested: 250000,
      projected: 1150000,
      overage: 150000,
      fundName: undefined,
      categoryName: undefined,
    })
    expect(extractFinanceError(legacyError, 'Gagal')).toContain('Saldo')
  })
})
