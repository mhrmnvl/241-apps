import { MONTH_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import type { StudentBillItem } from '../../shared/types'

const ACADEMIC_MONTH_ORDER = [7, 8, 9, 10, 11, 12, 1, 2, 3, 4, 5, 6] as const

export interface MonthlyMatrixCell {
  month: number
  monthLabel: string
  billed: number
  paid: number
  remaining: number
  status: 'NONE' | 'PAID' | 'PARTIAL' | 'OPEN'
}

export interface StudentMonthlyMatrixResult {
  hasMonthlyBills: boolean
  months: MonthlyMatrixCell[]
  nonMonthlySummary: {
    count: number
    billed: number
    paid: number
    remaining: number
  }
}

export function buildStudentMonthlyMatrix(
  bills: readonly Pick<
    StudentBillItem,
    | 'periodYear'
    | 'periodMonth'
    | 'totalAmount'
    | 'waivedAmount'
    | 'writtenOffAmount'
    | 'paidAmount'
    | 'remainingAmount'
    | 'status'
  >[],
): StudentMonthlyMatrixResult {
  const byMonth = new Map<
    number,
    { billed: number; paid: number; remaining: number }
  >()
  const nonMonthlySummary = { count: 0, billed: 0, paid: 0, remaining: 0 }
  let hasMonthlyBills = false

  for (const bill of bills) {
    if (bill.status === 'VOIDED') continue
    const netBilled = Math.max(
      0,
      bill.totalAmount - bill.waivedAmount - bill.writtenOffAmount,
    )
    if (bill.periodMonth && bill.periodMonth >= 1 && bill.periodMonth <= 12) {
      hasMonthlyBills = true
      const existing = byMonth.get(bill.periodMonth) ?? {
        billed: 0,
        paid: 0,
        remaining: 0,
      }
      existing.billed += netBilled
      existing.paid += bill.paidAmount
      existing.remaining += bill.remainingAmount
      byMonth.set(bill.periodMonth, existing)
    } else {
      nonMonthlySummary.count += 1
      nonMonthlySummary.billed += netBilled
      nonMonthlySummary.paid += bill.paidAmount
      nonMonthlySummary.remaining += bill.remainingAmount
    }
  }

  const months: MonthlyMatrixCell[] = ACADEMIC_MONTH_ORDER.map((month) => {
    const entry = byMonth.get(month)
    const monthLabel = MONTH_NAMES[month - 1] ?? String(month)
    if (!entry) {
      return {
        month,
        monthLabel,
        billed: 0,
        paid: 0,
        remaining: 0,
        status: 'NONE',
      }
    }
    const status: MonthlyMatrixCell['status'] =
      entry.remaining <= 0 && entry.billed > 0
        ? 'PAID'
        : entry.paid > 0
          ? 'PARTIAL'
          : 'OPEN'
    return {
      month,
      monthLabel,
      billed: entry.billed,
      paid: entry.paid,
      remaining: entry.remaining,
      status,
    }
  })

  return { hasMonthlyBills, months, nonMonthlySummary }
}
