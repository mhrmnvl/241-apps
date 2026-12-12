import { getIndonesianErrorMessage } from '@mts241alikhlash/web-shared/utils/error-handler'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'

const GENERIC_ENGLISH_MESSAGES = new Set([
  'bad request',
  'conflict',
  'forbidden',
  'internal server error',
  'not found',
  'too many requests',
  'unauthorized',
])

export function errorStatus(err: unknown): number | null {
  if (err instanceof ServiceRequestError) return err.response.status
  return null
}

function pickDirectBackendMessage(err: unknown): string | null {
  if (!(err instanceof ServiceRequestError)) return null
  const msg = err.response.data.message
  if (typeof msg !== 'string') return null
  const trimmed = msg.trim()
  if (!trimmed) return null
  if (GENERIC_ENGLISH_MESSAGES.has(trimmed.toLowerCase())) return null
  return trimmed
}

export function extractAdmissionError(err: unknown, fallback: string): string {
  const status = errorStatus(err)
  if (status === 429) {
    return 'Terlalu banyak permintaan. Silakan tunggu sebentar lalu coba lagi.'
  }
  const direct = pickDirectBackendMessage(err)
  if (direct && (status === 400 || status === 404 || status === 409)) {
    return direct
  }
  if (status === 400) return fallback
  if (status === 409) {
    return 'Terjadi konflik data. Muat ulang halaman lalu coba lagi.'
  }
  return getIndonesianErrorMessage(err, fallback)
}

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
