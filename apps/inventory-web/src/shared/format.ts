import { createErrorReader } from '@mts241alikhlash/web-shared/utils/error-reader'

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

export const extractInventoryError = createErrorReader(INVENTORY_ERROR_MESSAGES)
