import { createErrorReader } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'

export function errorStatus(err: unknown): number | null {
  if (err instanceof ServiceRequestError) return err.response.status
  return null
}

export const extractAdmissionError = createErrorReader()

function isRecordWithMessage(value: unknown): value is { message?: unknown } {
  return typeof value === 'object' && value !== null && 'message' in value
}

export async function extractAdmissionBlobError(
  err: unknown,
  fallback: string,
): Promise<string> {
  if (err instanceof ServiceRequestError) {
    const rawData: unknown = err.response.data
    if (rawData instanceof Blob) {
      try {
        const text = await rawData.text()
        const parsed: unknown = JSON.parse(text)
        if (
          isRecordWithMessage(parsed) &&
          typeof parsed.message === 'string' &&
          parsed.message.trim().length > 0
        ) {
          return parsed.message.trim()
        }
      } catch {
        return fallback
      }
    }
  }
  return extractAdmissionError(err, fallback)
}
