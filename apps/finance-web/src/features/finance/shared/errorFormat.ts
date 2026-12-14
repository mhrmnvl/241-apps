import { getIndonesianErrorMessage } from '@mts241alikhlash/web-shared/utils/error-handler'
import { FINANCE_ERROR_MESSAGES } from './config'

interface ErrorDataShape {
  code?: string
  message?: string | string[]
  details?: Record<string, unknown>
}

interface ErrorLikeShape {
  code?: string
  message?: string
  response?: { data?: ErrorDataShape }
}

function asErrorShape(error: unknown): ErrorLikeShape | null {
  if (!error || typeof error !== 'object') return null
  return error
}

export function extractFinanceErrorCode(error: unknown): string | undefined {
  const shape = asErrorShape(error)
  return shape?.response?.data?.code ?? shape?.code
}

export interface OverBudgetDetails {
  planned: number
  realized: number
  requested: number
  projected: number
  overage: number
  fundName?: string
  categoryName?: string
}

function numberFromDetails(
  details: Record<string, unknown> | undefined,
  keys: readonly string[],
): number | undefined {
  for (const key of keys) {
    const val = details?.[key]
    if (typeof val === 'number' && Number.isFinite(val)) return val
  }
  return undefined
}

function numberFromMessage(
  message: string,
  labels: readonly string[],
): number | undefined {
  for (const label of labels) {
    const match = new RegExp(`${label}:\\s*(-?\\d+(?:\\.\\d+)?)`, 'i').exec(
      message,
    )
    if (match?.[1]) return Number(match[1])
  }
  return undefined
}

export function extractOverBudgetDetails(
  error: unknown,
  fallbackRequested = 0,
): OverBudgetDetails {
  const shape = asErrorShape(error)
  const data = shape?.response?.data
  const details = data?.details
  const message = Array.isArray(data?.message)
    ? data.message.join(' ')
    : (data?.message ?? shape?.message ?? '')

  const planned =
    numberFromDetails(details, ['planned', 'plannedAmount']) ??
    numberFromMessage(message, ['rencana', 'planned']) ??
    0
  const realized =
    numberFromDetails(details, ['realized', 'realizedBefore']) ??
    numberFromMessage(message, ['realisasi', 'realized']) ??
    0
  const parsedProjected =
    numberFromDetails(details, ['projected', 'projectedAfter']) ??
    numberFromMessage(message, ['proyeksi', 'projected'])
  const parsedRequested =
    numberFromDetails(details, ['requested', 'amount']) ??
    numberFromMessage(message, ['requested', 'diajukan'])
  const requested =
    parsedRequested ??
    (fallbackRequested > 0
      ? fallbackRequested
      : parsedProjected !== undefined
        ? Math.max(0, parsedProjected - realized)
        : 0)
  const projected = parsedProjected ?? realized + requested
  const overage =
    numberFromDetails(details, ['overage']) ??
    numberFromMessage(message, ['selisih', 'overage']) ??
    Math.max(0, projected - planned)
  const fundName =
    typeof details?.fundName === 'string' ? details.fundName : undefined
  const categoryName =
    typeof details?.categoryName === 'string' ? details.categoryName : undefined

  return {
    planned,
    realized,
    requested,
    projected,
    overage,
    fundName,
    categoryName,
  }
}

export function extractFinanceError(error: unknown, fallback: string): string {
  const shape = asErrorShape(error)
  const code = shape?.response?.data?.code ?? shape?.code
  if (code && FINANCE_ERROR_MESSAGES[code]) {
    return FINANCE_ERROR_MESSAGES[code]
  }
  const rawMessage = shape?.response?.data?.message
  if (typeof rawMessage === 'string' && rawMessage.trim().length > 0) {
    const translated = getIndonesianErrorMessage(error, '')
    return translated || rawMessage
  }
  if (Array.isArray(rawMessage) && rawMessage.length > 0) {
    return rawMessage.join(', ')
  }
  return getIndonesianErrorMessage(error, fallback)
}
