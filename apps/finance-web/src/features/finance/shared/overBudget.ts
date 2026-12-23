import { readFailure } from '@mts241alikhlash/web-shared/utils/error-reader'

export interface OverBudgetDetails {
  planned: number
  realized: number
  requested: number
  projected: number
  overage: number
}

export function readOverBudget(error: unknown): OverBudgetDetails | null {
  const { code, data } = readFailure(error)
  if (code !== 'OVER_BUDGET_CONFIRMATION_REQUIRED') return null
  const realized = Number(data.realized)
  const projected = Number(data.projected)
  return {
    planned: Number(data.planned),
    realized,
    requested: projected - realized,
    projected,
    overage: Number(data.overage),
  }
}
