export const FINANCE_ERROR_MESSAGES: Record<string, string> = {
  SYSTEM_ACCOUNT_IMMUTABLE:
    'Akun sistem tidak dapat diubah struktur atau status aktifnya.',
  SYSTEM_FUND_IMMUTABLE:
    'Pos sistem tidak dapat dihapus atau diubah struktur utamanya.',
  SAVINGS_OPENING_USE_SUBLEDGER:
    'Saldo awal pos tabungan harus dimasukkan melalui subledger tabungan santri.',
  SAVINGS_TRANSFER_FORBIDDEN:
    'Pos Tabungan tidak dapat digunakan pada transaksi kas harian atau pindah pos.',
  PERIOD_CLOSED: 'Periode fiskal tersebut sudah ditutup.',
  INSUFFICIENT_BALANCE:
    'Saldo akun kas atau saldo pos tidak mencukupi untuk transaksi ini.',
  PENDING_APPROVAL_EXISTS:
    'Periode belum dapat ditutup karena masih ada transaksi menunggu persetujuan.',
  CATEGORY_COA_MISMATCH:
    'Arah kategori harus sesuai dengan tipe akun COA (Pemasukan ke Pendapatan, Pengeluaran ke Beban).',
  UNBALANCED_JOURNAL: 'Total Debit harus sama dengan Total Kredit.',
  INVALID_PROOF_FILE:
    'Berkas bukti tidak valid. Gunakan file PDF, JPG, atau PNG maksimal 5 MB.',
  OVER_BUDGET_CONFIRMATION_REQUIRED:
    'Nominal transaksi melebihi anggaran yang ditetapkan. Konfirmasi diperlukan untuk melanjutkan.',
  DUPLICATE_SOURCE_REF:
    'Referensi sumber jurnal tersebut sudah pernah dicatat.',
  INVALID_FEE_CONFIGURATION:
    'Konfigurasi tarif, akun COA, atau aturan keringanan tidak valid.',
  BILL_ALREADY_VOIDED: 'Tagihan sudah berstatus dibatalkan.',
  BILL_HAS_PAYMENTS:
    'Tagihan yang sudah memiliki pembayaran tidak dapat dibatalkan.',
  OVERPAYMENT_NOT_ALLOWED:
    'Nominal alokasi melebihi sisa tagihan yang tersedia.',
  PAYMENT_ALREADY_VOIDED: 'Pembayaran sudah berstatus dibatalkan.',
  INSUFFICIENT_SAVINGS_BALANCE: 'Saldo tabungan santri tidak mencukupi.',
  SAVINGS_TX_ALREADY_VOIDED: 'Transaksi tabungan sudah berstatus dibatalkan.',
  ALREADY_IMPORTED:
    'Item PPDB atau daftar gaji tersebut sudah pernah diposting ke jurnal.',
  SUPERSEDED_PAYROLL_RUN:
    'Daftar gaji tersebut sudah digantikan oleh daftar gaji penyesuaian berikutnya.',
  INVALID_PAYROLL_ALLOCATION:
    'Alokasi gaji per pos atau akun pemulihan tidak valid.',
  INVALID_ADMISSION_PAYMENT:
    'Data pembayaran PPDB tidak valid atau tidak dapat diposting.',
  BUDGET_PLAN_NOT_DRAFT:
    'Hanya rencana anggaran berstatus Draf yang dapat diubah.',
  BUDGET_PLAN_EMPTY:
    'Rencana anggaran harus memiliki minimal satu baris pos dan kategori.',
  INVALID_BUDGET_CONFIGURATION:
    'Konfigurasi tahun ajaran, tanggal, atau baris anggaran RAPBM tidak valid.',
}
