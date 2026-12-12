import { getIndonesianErrorMessage } from '@mts241alikhlash/web-shared/utils/error-handler'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'

export interface CategoryInUseError {
  count: number
  sampleTitles: string[]
}

const GENERIC_ENGLISH_MESSAGES = new Set([
  'conflict',
  'bad request',
  'unauthorized',
  'forbidden',
  'not found',
  'unprocessable entity',
  'internal server error',
])

const STATUS_FALLBACK_RE = /^request failed with status \d+$/i
const DEFAULT_FALLBACK = 'Terjadi kesalahan. Silakan coba lagi.'

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null
}

function readStringArray(value: unknown): string[] {
  if (!Array.isArray(value)) return []
  return value.filter((item): item is string => typeof item === 'string')
}

function readResponseEnvelope(err: unknown): {
  status: number | undefined
  code: string | undefined
  data: Record<string, unknown> | undefined
} {
  if (err instanceof ServiceRequestError) {
    const rawData: unknown = err.response.data
    const data = isRecord(rawData) ? rawData : undefined
    return {
      status: err.response.status,
      code: err.code ?? err.response.data.code,
      data,
    }
  }
  if (!isRecord(err)) {
    return { status: undefined, code: undefined, data: undefined }
  }
  const response = isRecord(err.response) ? err.response : undefined
  const data = response && isRecord(response.data) ? response.data : undefined
  const status =
    response && typeof response.status === 'number'
      ? response.status
      : undefined
  const directCode = typeof err.code === 'string' ? err.code : undefined
  const bodyCode = data && typeof data.code === 'string' ? data.code : undefined
  return { status, code: directCode ?? bodyCode, data }
}

export function isConflictError(err: unknown): boolean {
  return readResponseEnvelope(err).status === 409
}

export function parseMissingFields(err: unknown): string[] {
  const { status, data } = readResponseEnvelope(err)
  if (status !== 422 || !data) return []
  return readStringArray(data.missingFields)
}

export function parseCategoryInUseError(
  err: unknown,
): CategoryInUseError | null {
  const { status, code, data } = readResponseEnvelope(err)
  if (status !== 409 || code !== 'CATEGORY_IN_USE' || !data) return null
  if (typeof data.count !== 'number') return null
  return {
    count: data.count,
    sampleTitles: readStringArray(data.sampleTitles),
  }
}

export function getPortalErrorMessage(
  err: unknown,
  fallback = DEFAULT_FALLBACK,
): string {
  const inUse = parseCategoryInUseError(err)
  if (inUse) {
    const sample = inUse.sampleTitles.length
      ? ` Contoh: ${inUse.sampleTitles.slice(0, 3).join(', ')}.`
      : ''
    return `Kategori masih dipakai oleh ${inUse.count} konten.${sample} Nonaktifkan kategori ini jika tidak ingin dipakai lagi.`
  }

  const { status, data } = readResponseEnvelope(err)
  if (status !== undefined && status >= 400 && status < 500 && data) {
    const rawMessage = data.message
    if (Array.isArray(rawMessage)) {
      const joined = readStringArray(rawMessage)
        .map((item) => item.trim())
        .filter((item) => item.length > 0)
        .join(', ')
      if (joined.length > 0) return joined
    }
    if (typeof rawMessage === 'string') {
      const trimmed = rawMessage.trim()
      const lower = trimmed.toLowerCase()
      if (
        trimmed.length > 0 &&
        !GENERIC_ENGLISH_MESSAGES.has(lower) &&
        !STATUS_FALLBACK_RE.test(trimmed)
      ) {
        return trimmed
      }
    }
  }

  return getIndonesianErrorMessage(err, fallback)
}
