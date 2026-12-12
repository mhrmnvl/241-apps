import { getIndonesianErrorMessage } from '@mts241alikhlash/web-shared/utils/error-handler'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'

const RUPIAH_FORMATTER = new Intl.NumberFormat('id-ID', {
  style: 'currency',
  currency: 'IDR',
  minimumFractionDigits: 0,
  maximumFractionDigits: 0,
})

const DATE_FORMATTER = new Intl.DateTimeFormat('id-ID', {
  day: '2-digit',
  month: 'short',
  year: 'numeric',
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

export function formatRupiah(value: number | null | undefined): string {
  if (value === null || value === undefined || Number.isNaN(value)) return '-'
  return RUPIAH_FORMATTER.format(value)
}

export function formatInventoryDate(iso: string | null | undefined): string {
  if (!iso) return '-'
  const match = /^(\d{4}-\d{2}-\d{2})/.exec(iso)
  if (!match) return '-'
  const [year, month, day] = match[1].split('-').map(Number)
  return DATE_FORMATTER.format(new Date(Date.UTC(year, month - 1, day)))
}

export function formatInventoryDateTime(
  iso: string | null | undefined,
): string {
  if (!iso) return '-'
  const parsed = new Date(iso)
  if (Number.isNaN(parsed.getTime())) return '-'
  return `${DATETIME_FORMATTER.format(parsed)} WIB`
}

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
