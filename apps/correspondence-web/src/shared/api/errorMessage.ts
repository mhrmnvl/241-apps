import { createErrorReader } from '@mts241alikhlash/web-shared/utils/error-reader'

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

export const extractCorrespondenceError = createErrorReader(
  CORRESPONDENCE_ERROR_CODES,
)
