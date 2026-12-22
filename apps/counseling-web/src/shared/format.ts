import {
  formatTime,
  formatWeekday,
  toDateInput,
  toTimeInput,
  type DateValue,
} from '@mts241alikhlash/web-shared/utils/format'
import { getIndonesianErrorMessage } from '@mts241alikhlash/web-shared/utils/error-handler'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'

const ROMAN_MONTHS = [
  'I',
  'II',
  'III',
  'IV',
  'V',
  'VI',
  'VII',
  'VIII',
  'IX',
  'X',
  'XI',
  'XII',
] as const

const COUNSELING_ERROR_MESSAGES: Record<string, string> = {
  STUDENT_NOT_FOUND: 'Data santri tidak ditemukan.',
  STUDENT_REQUIRED: 'Data santri wajib dipilih.',
  INVALID_REFERENCE: 'Referensi data tidak ditemukan atau sudah dihapus.',
  SIGNER_NOT_FOUND: 'Penandatangan surat tidak ditemukan.',
  FILE_TOO_LARGE: 'Ukuran berkas melebihi batas maksimal yang diizinkan.',
}

export function normalizeTimeHm(raw: string | null | undefined): string {
  if (!raw) return ''
  const match = /^([01]\d|2[0-3])[:.]([0-5]\d)/.exec(raw.trim())
  return match ? `${match[1]}:${match[2]}` : ''
}

export function formatTimeWib(raw: string | null | undefined): string {
  const trimmed = raw?.trim() ?? ''
  if (!trimmed) return '-'
  const clock = toTimeInput(trimmed)
  const text = clock ? formatTime(clock) : trimmed
  return /\bWIB\b/i.test(text) ? text : `${text} WIB`
}

export function weekdayOrEmpty(value: DateValue): string {
  return toDateInput(value) ? formatWeekday(value) : ''
}

export function toRomanMonth(month: number): string {
  if (!Number.isInteger(month) || month < 1 || month > 12) return ''
  return ROMAN_MONTHS[month - 1] ?? ''
}

export function formatRomanMonth(iso: string | null | undefined): string {
  return toRomanMonth(Number(toDateInput(iso).slice(5, 7))) || '-'
}

const ENGLISH_STATUS_MESSAGE_RE =
  /^(?:forbidden|unauthorized|not found|bad request|conflict|unprocessable entity|internal server error|request failed with status \d+)$/i

export function extractCounselingError(
  error: unknown,
  fallback: string,
): string {
  if (error instanceof ServiceRequestError) {
    const code = error.code ?? error.response.data.code
    if (code && COUNSELING_ERROR_MESSAGES[code]) {
      return COUNSELING_ERROR_MESSAGES[code]
    }
    const status = error.response.status
    if (status >= 400 && status < 500 && status !== 401 && status !== 403) {
      const raw = error.response.data.message
      if (typeof raw === 'string') {
        const trimmed = raw.trim()
        if (trimmed.length > 0 && !ENGLISH_STATUS_MESSAGE_RE.test(trimmed)) {
          return trimmed
        }
      }
      if (Array.isArray(raw) && raw.length > 0) {
        return raw.join(', ')
      }
    }
  }
  return getIndonesianErrorMessage(error, fallback)
}
