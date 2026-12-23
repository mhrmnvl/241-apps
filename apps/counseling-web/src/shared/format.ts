import { createErrorReader } from '@mts241alikhlash/web-shared/utils/error-reader'
import { romanNumeral } from '@mts241alikhlash/web-shared/utils/grade'
import {
  formatTime,
  formatWeekday,
  toDateInput,
  toTimeInput,
  type DateValue,
} from '@mts241alikhlash/web-shared/utils/format'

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

export function formatRomanMonth(iso: string | null | undefined): string {
  return romanNumeral(Number(toDateInput(iso).slice(5, 7))) || '-'
}

export const extractCounselingError = createErrorReader(
  COUNSELING_ERROR_MESSAGES,
)
