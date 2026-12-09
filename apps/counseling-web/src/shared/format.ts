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

const SHORT_DATE_FORMATTER = new Intl.DateTimeFormat('id-ID', {
  day: '2-digit',
  month: 'short',
  year: 'numeric',
  timeZone: 'UTC',
})

const LONG_DATE_FORMATTER = new Intl.DateTimeFormat('id-ID', {
  day: 'numeric',
  month: 'long',
  year: 'numeric',
  timeZone: 'UTC',
})

const WEEKDAY_FORMATTER = new Intl.DateTimeFormat('id-ID', {
  weekday: 'long',
  timeZone: 'UTC',
})

const DATETIME_FORMATTER = new Intl.DateTimeFormat('id-ID', {
  day: '2-digit',
  month: 'short',
  year: 'numeric',
  hour: '2-digit',
  minute: '2-digit',
  timeZone: 'Asia/Jakarta',
})

const JAKARTA_PARTS_FORMATTER = new Intl.DateTimeFormat('en-US', {
  year: 'numeric',
  month: '2-digit',
  day: '2-digit',
  timeZone: 'Asia/Jakarta',
})

const COUNSELING_ERROR_MESSAGES: Record<string, string> = {
  STUDENT_NOT_FOUND: 'Data santri tidak ditemukan.',
  STUDENT_REQUIRED: 'Data santri wajib dipilih.',
  INVALID_REFERENCE: 'Referensi data tidak ditemukan atau sudah dihapus.',
  SIGNER_NOT_FOUND: 'Penandatangan surat tidak ditemukan.',
  FILE_TOO_LARGE: 'Ukuran berkas melebihi batas maksimal yang diizinkan.',
}

interface DateParts {
  year: number
  month: number
  day: number
}

function extractDateParts(iso: string | null | undefined): DateParts | null {
  if (!iso) return null
  const plainMatch = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso.trim())
  if (plainMatch) {
    const year = Number(plainMatch[1])
    const month = Number(plainMatch[2])
    const day = Number(plainMatch[3])
    const probe = new Date(Date.UTC(year, month - 1, day))
    if (
      probe.getUTCFullYear() !== year ||
      probe.getUTCMonth() + 1 !== month ||
      probe.getUTCDate() !== day
    ) {
      return null
    }
    return { year, month, day }
  }

  const parsed = new Date(iso)
  if (Number.isNaN(parsed.getTime())) return null
  const parts = JAKARTA_PARTS_FORMATTER.formatToParts(parsed)
  const year = Number(parts.find((p) => p.type === 'year')?.value)
  const month = Number(parts.find((p) => p.type === 'month')?.value)
  const day = Number(parts.find((p) => p.type === 'day')?.value)
  if (!year || !month || !day) return null
  return { year, month, day }
}

export function formatSlashDate(iso: string | null | undefined): string {
  const parts = extractDateParts(iso)
  if (!parts) return '-'
  const dd = String(parts.day).padStart(2, '0')
  const mm = String(parts.month).padStart(2, '0')
  return `${dd}/${mm}/${parts.year}`
}

export function formatCounselingDate(iso: string | null | undefined): string {
  const parts = extractDateParts(iso)
  if (!parts) return '-'
  return SHORT_DATE_FORMATTER.format(
    new Date(Date.UTC(parts.year, parts.month - 1, parts.day)),
  )
}

export function formatLongDate(iso: string | null | undefined): string {
  const parts = extractDateParts(iso)
  if (!parts) return '-'
  return LONG_DATE_FORMATTER.format(
    new Date(Date.UTC(parts.year, parts.month - 1, parts.day)),
  )
}

export function formatWeekdayId(iso: string | null | undefined): string {
  const parts = extractDateParts(iso)
  if (!parts) return ''
  return WEEKDAY_FORMATTER.format(
    new Date(Date.UTC(parts.year, parts.month - 1, parts.day)),
  )
}

export function formatCounselingDateTime(
  iso: string | null | undefined,
): string {
  if (!iso) return '-'
  const parsed = new Date(iso)
  if (Number.isNaN(parsed.getTime())) return '-'
  return `${DATETIME_FORMATTER.format(parsed)} WIB`
}

export function formatTimeHm(time: string | null | undefined): string {
  if (!time) return '-'
  const match = /^(\d{2}:\d{2})/.exec(time.trim())
  return match ? match[1] : '-'
}

export function normalizeTimeHm(raw: string | null | undefined): string {
  if (!raw) return ''
  const match = /^([01]\d|2[0-3])[:.]([0-5]\d)/.exec(raw.trim())
  return match ? `${match[1]}:${match[2]}` : ''
}

export function formatTimeWib(raw: string | null | undefined): string {
  const trimmed = raw?.trim() ?? ''
  if (!trimmed) return '-'
  return /\bWIB\b/i.test(trimmed) ? trimmed : `${trimmed} WIB`
}

export function todayJakartaIso(): string {
  const parts = JAKARTA_PARTS_FORMATTER.formatToParts(new Date())
  const year = parts.find((p) => p.type === 'year')?.value ?? '2026'
  const month = parts.find((p) => p.type === 'month')?.value ?? '01'
  const day = parts.find((p) => p.type === 'day')?.value ?? '01'
  return `${year}-${month}-${day}`
}

export function nowJakartaHm(date: Date = new Date()): string {
  const parts = new Intl.DateTimeFormat('en-GB', {
    hour: '2-digit',
    minute: '2-digit',
    hourCycle: 'h23',
    timeZone: 'Asia/Jakarta',
  }).formatToParts(date)
  const hour = parts.find((p) => p.type === 'hour')?.value ?? '07'
  const minute = parts.find((p) => p.type === 'minute')?.value ?? '00'
  return `${hour}:${minute}`
}

export function toRomanMonth(month: number): string {
  if (!Number.isInteger(month) || month < 1 || month > 12) return ''
  return ROMAN_MONTHS[month - 1] ?? ''
}

export function formatRomanMonth(iso: string | null | undefined): string {
  const parts = extractDateParts(iso)
  return parts ? toRomanMonth(parts.month) : '-'
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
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
