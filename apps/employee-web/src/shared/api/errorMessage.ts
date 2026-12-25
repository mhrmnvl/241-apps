import { readFailure } from '@mts241alikhlash/web-shared/utils/error-reader'
import { notifyError } from '@mts241alikhlash/web-shared/utils/notify-error'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/request-error'

export interface IncompleteRecord {
  userId: string
  displayName: string | null
  date: string
}

export function notifyEmployeeError(error: unknown, fallback: string): void {
  notifyError(error, fallback)
}

export function isHttpStatus(error: unknown, status: number): boolean {
  if (error instanceof ServiceRequestError) {
    return error.response.status === status
  }
  if (error && typeof error === 'object' && 'response' in error) {
    const res = (error as { response?: { status?: number } }).response
    return res?.status === status
  }
  return false
}

export function extractUnconfiguredEmployees(error: unknown): string[] {
  const raw = readFailure(error).data.employees
  if (!Array.isArray(raw)) return []
  return raw.filter((item): item is string => typeof item === 'string')
}

export function extractIncompleteRecords(error: unknown): IncompleteRecord[] {
  const raw = readFailure(error).data.incomplete
  if (!Array.isArray(raw)) return []
  return raw
    .filter(
      (item): item is Record<string, unknown> =>
        Boolean(item) && typeof item === 'object',
    )
    .filter(
      (item) =>
        typeof item.userId === 'string' && typeof item.date === 'string',
    )
    .map((item) => ({
      userId: item.userId as string,
      displayName:
        typeof item.displayName === 'string' ? item.displayName : null,
      date: item.date as string,
    }))
}
