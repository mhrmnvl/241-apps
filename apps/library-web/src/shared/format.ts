import { createErrorReader } from '@mts241alikhlash/web-shared/utils/error-reader'

const LIBRARY_ERROR_MESSAGES: Record<string, string> = {
  COPY_NOT_AVAILABLE: 'Eksemplar buku sedang tidak tersedia untuk dipinjam.',
  COPY_BORROWED:
    'Eksemplar sedang dipinjam dan tidak dapat diubah atau dihapus.',
  COPY_BORROWED_OR_MISSING: 'Eksemplar sedang dipinjam atau tidak ditemukan.',
  COPY_STATUS_MANAGED_BY_CIRCULATION:
    'Status dipinjam hanya dikelola melalui sirkulasi peminjaman.',
  BORROWER_NOT_FOUND: 'Data peminjam tidak ditemukan.',
  BORROWER_NOT_ACTIVE: 'Hanya santri berstatus aktif yang dapat meminjam buku.',
  LOAN_QUOTA_EXCEEDED: 'Batas maksimal peminjaman aktif sudah tercapai.',
  BORROWER_HAS_OVERDUE: 'Peminjam masih memiliki pinjaman terlambat.',
  BORROWER_HAS_UNPAID_FINE: 'Peminjam masih memiliki denda yang belum lunas.',
  LOAN_NOT_ACTIVE: 'Peminjaman ini sudah ditutup.',
  LOAN_OVERDUE_CANNOT_RENEW: 'Peminjaman terlambat tidak dapat diperpanjang.',
  RENEWAL_LIMIT_REACHED: 'Batas maksimal perpanjangan sudah tercapai.',
  CATEGORY_IN_USE: 'Kategori masih digunakan oleh judul buku aktif.',
  TITLE_HAS_COPIES: 'Judul buku masih memiliki eksemplar aktif.',
  INVALID_REFERENCE: 'Referensi data tidak ditemukan atau sudah dihapus.',
  FINE_ALREADY_SETTLED: 'Denda ini sudah dilunasi atau dibebaskan.',
}

export const extractLibraryError = createErrorReader(LIBRARY_ERROR_MESSAGES)
