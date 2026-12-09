import { getIndonesianErrorMessage } from '@mts241alikhlash/web-shared/utils/error-handler'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'

const CORRESPONDENCE_ERROR_CODES: Record<string, string> = {
  CATEGORY_CODE_EXISTS: 'Kode kategori surat sudah digunakan.',
  SEQUENCE_BELOW_USED:
    'Nomor urut tidak boleh lebih kecil dari nomor surat yang sudah digunakan.',
  SIGNER_INACTIVE_DEFAULT:
    'Penandatangan tidak aktif tidak dapat dijadikan default.',
  LETTER_IMMUTABLE:
    'Surat yang sudah diterbitkan atau dibatalkan tidak dapat diubah.',
  LETTER_STATUS_INVALID: 'Status surat tidak mengizinkan tindakan ini.',
  LETTER_MODE_INVALID: 'Mode surat tidak valid untuk tindakan ini.',
  LETTER_CONCURRENT_MODIFICATION:
    'Surat sedang diubah oleh pengguna lain. Muat ulang lalu coba lagi.',
  LETTER_CATEGORY_LOCKED:
    'Kategori surat tidak dapat diubah setelah nomor dipesan.',
  LETTER_YEAR_LOCKED: 'Tahun surat tidak dapat diubah setelah nomor dipesan.',
  SIGNER_REQUIRED:
    'Penandatangan aktif wajib dipilih sebelum menerbitkan surat.',
  DECREE_SECTIONS_INVALID:
    'Struktur Surat Keputusan belum lengkap atau tidak valid.',
  INCOMING_YEAR_LOCKED:
    'Tahun tanggal terima tidak dapat diubah karena nomor agenda sudah dikunci per tahun.',
  ASSIGNEE_NAME_REQUIRED: 'Nama penerima disposisi wajib diisi.',
  EMPTY_FILE: 'Berkas unggahan tidak boleh kosong.',
  FILE_TOO_LARGE: 'Ukuran berkas melebihi batas maksimal 5 MB.',
  INVALID_FILE_TYPE: 'Tipe berkas tidak diizinkan atau tidak valid.',
  INVALID_MULTIPART: 'Data unggahan berkas tidak valid.',
  DUPLICATE_RECORD:
    'Data tersebut sudah terdaftar atau konflik dengan data lain.',
  INVALID_REFERENCE: 'Referensi data terkait tidak valid.',
}

const GENERIC_ENGLISH_MESSAGES = new Set([
  'conflict',
  'bad request',
  'unauthorized',
  'forbidden',
  'not found',
  'internal server error',
])

const GENERIC_409_FALLBACK =
  'Terjadi konflik data. Periksa kembali kode atau nomor urut yang dimasukkan.'

export interface ExtractErrorOptions {
  conflictFallback?: string
}

interface ParsedErrorDetails {
  code: string | undefined
  status: number | undefined
  rawMessage: string | string[] | undefined
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null
}

function readStringOrList(value: unknown): string | string[] | undefined {
  if (typeof value === 'string') return value
  if (Array.isArray(value)) {
    const strings = value.filter(
      (item): item is string => typeof item === 'string',
    )
    return strings.length > 0 ? strings : undefined
  }
  return undefined
}

function readErrorDetails(error: unknown): ParsedErrorDetails {
  if (error instanceof ServiceRequestError) {
    return {
      code: error.code ?? error.response.data.code,
      status: error.response.status,
      rawMessage: error.response.data.message,
    }
  }
  if (!isRecord(error)) {
    return { code: undefined, status: undefined, rawMessage: undefined }
  }
  const response = isRecord(error.response) ? error.response : undefined
  const data = response && isRecord(response.data) ? response.data : undefined
  const directCode = typeof error.code === 'string' ? error.code : undefined
  const bodyCode = data && typeof data.code === 'string' ? data.code : undefined
  const status =
    response && typeof response.status === 'number'
      ? response.status
      : undefined
  const rawMessage = data ? readStringOrList(data.message) : undefined
  return {
    code: directCode ?? bodyCode,
    status,
    rawMessage,
  }
}

export function extractCorrespondenceError(
  error: unknown,
  fallback: string,
  options: ExtractErrorOptions = {},
): string {
  const { code, status, rawMessage } = readErrorDetails(error)

  if (code && Object.hasOwn(CORRESPONDENCE_ERROR_CODES, code)) {
    const mapped = CORRESPONDENCE_ERROR_CODES[code]
    if (mapped) return mapped
  }

  if (status !== undefined && status >= 400 && status < 500) {
    if (Array.isArray(rawMessage)) {
      const joined = rawMessage
        .map((item) => item.trim())
        .filter((item) => item.length > 0)
        .join(', ')
      if (joined.length > 0) return joined
    }

    if (typeof rawMessage === 'string') {
      const trimmed = rawMessage.trim()
      const lower = trimmed.toLowerCase()
      if (trimmed.length > 0 && !GENERIC_ENGLISH_MESSAGES.has(lower)) {
        return trimmed
      }
    }

    if (status === 409) {
      return options.conflictFallback ?? GENERIC_409_FALLBACK
    }
  }

  return getIndonesianErrorMessage(error, fallback)
}
