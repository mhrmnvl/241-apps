import { MONTH_NAMES } from './config'

export {
  extractFinanceError,
  extractFinanceErrorCode,
  extractOverBudgetDetails,
} from './errorFormat'
export type { OverBudgetDetails } from './errorFormat'

const RUPIAH_FORMATTER = new Intl.NumberFormat('id-ID', {
  style: 'currency',
  currency: 'IDR',
  minimumFractionDigits: 0,
  maximumFractionDigits: 0,
})

const ACCOUNTING_DATE_FORMATTER = new Intl.DateTimeFormat('id-ID', {
  day: '2-digit',
  month: 'short',
  year: 'numeric',
  timeZone: 'UTC',
})

export function formatRupiah(value: number | null | undefined): string {
  if (value === null || value === undefined || Number.isNaN(value)) return '-'
  return RUPIAH_FORMATTER.format(value)
}

export function formatMonthLabel(year: number, monthNumber: number): string {
  const monthName = MONTH_NAMES[monthNumber - 1] ?? String(monthNumber)
  return `${monthName} ${year}`
}

export function toAccountingDateInput(iso: string | null | undefined): string {
  if (!iso) return ''
  const match = /^(\d{4}-\d{2}-\d{2})/.exec(iso)
  return match?.[1] ?? ''
}

export function formatAccountingDate(iso: string | null | undefined): string {
  const datePart = toAccountingDateInput(iso)
  if (!datePart) return '-'
  const [year, month, day] = datePart.split('-').map(Number)
  return ACCOUNTING_DATE_FORMATTER.format(
    new Date(Date.UTC(year ?? 1970, (month ?? 1) - 1, day ?? 1)),
  )
}

export function todayIsoDate(): string {
  return new Intl.DateTimeFormat('en-CA', {
    timeZone: 'Asia/Jakarta',
  }).format(new Date())
}

export function isOperationalFund(fund: {
  kind: string
  code: string
}): boolean {
  return fund.kind !== 'SAVINGS' && fund.code !== 'TABUNGAN'
}

export function computeDebitCreditTotals(
  lines: readonly { debit?: number | null; credit?: number | null }[],
): { totalDebit: number; totalCredit: number; isBalanced: boolean } {
  let totalDebit = 0
  let totalCredit = 0
  for (const line of lines) {
    totalDebit += Number(line.debit) || 0
    totalCredit += Number(line.credit) || 0
  }
  return {
    totalDebit,
    totalCredit,
    isBalanced: totalDebit > 0 && totalDebit === totalCredit,
  }
}

export function formatPercent(value: number | null | undefined): string {
  if (value === null || value === undefined || !Number.isFinite(value)) {
    return '-'
  }
  return `${new Intl.NumberFormat('id-ID', {
    minimumFractionDigits: 0,
    maximumFractionDigits: 2,
  }).format(value)}%`
}

export function downloadBlobFile(blob: Blob, fileName: string): void {
  if (typeof URL.createObjectURL !== 'function') return
  const url = URL.createObjectURL(blob)
  const link = document.createElement('a')
  link.href = url
  link.download = fileName
  document.body.appendChild(link)
  link.click()
  link.remove()
  setTimeout(() => URL.revokeObjectURL(url), 1000)
}
