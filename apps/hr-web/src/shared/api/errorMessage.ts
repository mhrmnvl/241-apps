import { getIndonesianErrorMessage } from '@mts241alikhlash/web-shared/utils/error-handler'
import { notifyError } from '@mts241alikhlash/web-shared/utils/notify-error'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/request-error'

export interface IncompleteRecord {
  userId: string
  displayName: string | null
  date: string
}

export function extractErrorMessage(error: unknown, fallback: string): string {
  return getIndonesianErrorMessage(error, fallback)
}

export function notifyHrError(error: unknown, fallback: string): void {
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

function errorBodyObject(error: unknown): Record<string, unknown> | null {
  if (error instanceof ServiceRequestError) {
    return error.response.data as Record<string, unknown>
  }
  if (error && typeof error === 'object' && 'response' in error) {
    const data = (error as { response?: { data?: unknown } }).response?.data
    if (data && typeof data === 'object') {
      return data as Record<string, unknown>
    }
  }
  return null
}

export function extractUnconfiguredEmployees(error: unknown): string[] {
  const body = errorBodyObject(error)
  const raw = body?.employees
  if (!Array.isArray(raw)) return []
  return raw.filter((item): item is string => typeof item === 'string')
}

export function extractIncompleteRecords(error: unknown): IncompleteRecord[] {
  const body = errorBodyObject(error)
  const raw = body?.incomplete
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
