import { getIndonesianErrorMessage } from '@mts241alikhlash/web-shared/utils/error-handler'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'

const INVENTORY_ERROR_MESSAGES: Record<string, string> = {
  APPROVAL_NOT_PENDING:
    'Permintaan persetujuan ini sudah tidak berstatus menunggu.',
  CATEGORY_CYCLE:
    'Kategori induk tidak boleh membentuk siklus dengan subkategori.',
  INVALID_REFERENCE: 'Referensi data tidak ditemukan atau sudah dihapus.',
  INVALID_RETURN_ITEMS:
    'Daftar unit pengembalian tidak sesuai dengan data peminjaman.',
  INVALID_UNIT_STATUS:
    'Status peminjaman hanya dikelola otomatis oleh sistem sirkulasi.',
  INVALID_WORKFLOW_STEPS: 'Susunan tahap alur persetujuan tidak valid.',
  LOAN_ALREADY_RETURNED: 'Peminjaman ini sudah dikembalikan sebelumnya.',
  LOAN_NOT_RETURNABLE:
    'Peminjaman ini belum disetujui atau tidak dapat dikembalikan.',
  NO_NEXT_APPROVER: 'Tidak ada tahap penyetuju berikutnya pada alur ini.',
  PROTECTED_SYSTEM_STATUS:
    'Status bawaan sistem dilindungi dan tidak dapat diubah atau dihapus.',
  RESOURCE_IN_USE:
    'Data tidak dapat dihapus karena masih digunakan oleh data lain.',
  UNIT_NOT_FOUND: 'Unit aset tidak ditemukan.',
  UNIT_NOT_LENDABLE:
    'Unit aset sedang tidak tersedia atau tidak dapat dipinjam.',
  UNIT_STATUS_LOCKED:
    'Status unit sedang terkunci oleh proses peminjaman aktif.',
}

const ENGLISH_STATUS_MESSAGE_RE =
  /^(?:forbidden|unauthorized|not found|bad request|conflict|unprocessable entity|internal server error|request failed with status \d+)$/i

export function blankToNull(value: string | null | undefined): string | null {
  if (value === null || value === undefined) return null
  const trimmed = value.trim()
  return trimmed.length > 0 ? trimmed : null
}

export function blankToUndefined(
  value: string | null | undefined,
): string | undefined {
  if (value === null || value === undefined) return undefined
  const trimmed = value.trim()
  return trimmed.length > 0 ? trimmed : undefined
}

export function clampPageLimit(limit: number): number {
  if (!Number.isFinite(limit)) return 1
  return Math.min(100, Math.max(1, Math.trunc(limit)))
}

export function extractInventoryError(
  error: unknown,
  fallback: string,
): string {
  if (error instanceof ServiceRequestError) {
    const code = error.code ?? error.response.data.code
    if (code && INVENTORY_ERROR_MESSAGES[code]) {
      return INVENTORY_ERROR_MESSAGES[code]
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
