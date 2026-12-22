import { formatNumber } from '@mts241alikhlash/web-shared/utils/format'

export {
  extractFinanceError,
  extractFinanceErrorCode,
  extractOverBudgetDetails,
} from './errorFormat'
export type { OverBudgetDetails } from './errorFormat'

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
  const text = formatNumber(value)
  return text === '-' ? text : `${text}%`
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
