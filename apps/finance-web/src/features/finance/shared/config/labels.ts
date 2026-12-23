import type {
  AccountItem,
  AdmissionPaymentStatus,
  BudgetPlanStatus,
  CashAccountItem,
  CashTransactionItem,
  CashTransferItem,
  FundItem,
  JournalEntryItem,
  PayrollRunKind,
  TransactionCategoryItem,
} from '../types'

export const ACCOUNT_TYPE_LABELS: Record<AccountItem['type'], string> = {
  ASSET: 'Aset',
  LIABILITY: 'Kewajiban',
  NET_ASSET: 'Aset Neto',
  REVENUE: 'Pendapatan',
  EXPENSE: 'Beban',
}

export const NORMAL_BALANCE_LABELS: Record<
  AccountItem['normalBalance'],
  string
> = {
  DEBIT: 'Debit',
  CREDIT: 'Kredit',
}

export const RESTRICTION_LABELS: Record<FundItem['restriction'], string> = {
  UNRESTRICTED: 'Tidak Terikat',
  RESTRICTED: 'Terikat',
}

export const FUND_KIND_LABELS: Record<FundItem['kind'], string> = {
  OPERATIONAL: 'Operasional',
  SAVINGS: 'Tabungan',
}

export const CASH_ACCOUNT_TYPE_LABELS: Record<CashAccountItem['type'], string> =
  {
    CASH: 'Kas Tunai',
    BANK: 'Bank',
  }

export const CATEGORY_DIRECTION_LABELS: Record<
  TransactionCategoryItem['direction'],
  string
> = {
  INFLOW: 'Pemasukan',
  OUTFLOW: 'Pengeluaran',
}

export const CATEGORY_SCOPE_LABELS: Record<
  TransactionCategoryItem['scope'],
  string
> = {
  GENERAL: 'Umum',
  INTERNAL: 'Internal',
  EXTERNAL: 'Eksternal',
}

export const CASH_TRANSACTION_STATUS_LABELS: Record<
  CashTransactionItem['status'],
  string
> = {
  DRAFT: 'Draft',
  PENDING_APPROVAL: 'Menunggu Persetujuan',
  APPROVED: 'Disetujui',
  REJECTED: 'Ditolak',
  VOIDED: 'Dibatalkan',
}

export const TRANSFER_STATUS_LABELS: Record<
  CashTransferItem['status'],
  string
> = {
  POSTED: 'Diposting',
  VOIDED: 'Dibatalkan',
}

export const JOURNAL_STATUS_LABELS: Record<JournalEntryItem['status'], string> =
  {
    POSTED: 'Diposting',
    REVERSED: 'Dibalik',
  }

export const CASH_FLOW_SOURCE_LABELS: Record<
  JournalEntryItem['sourceType'],
  string
> = {
  OPENING_BALANCE: 'Saldo Awal Kas',
  CASH_INFLOW: 'Penerimaan Kas Lainnya',
  CASH_OUTFLOW: 'Pengeluaran Kas Lainnya',
  CASH_TRANSFER: 'Mutasi Antar Kas/Bank',
  FUND_TRANSFER: 'Mutasi Antar Pos/Dana',
  BILL_ISSUE: 'Penerbitan Tagihan',
  BILL_PAYMENT: 'Pembayaran Tagihan Siswa',
  BILL_WAIVER: 'Potongan Tagihan',
  BILL_WRITEOFF: 'Penghapusan Piutang',
  SAVINGS_DEPOSIT: 'Setoran Tabungan Siswa',
  SAVINGS_WITHDRAWAL: 'Penarikan Tabungan Siswa',
  ADMISSION_IMPORT: 'Penerimaan Pendaftaran PPDB',
  PAYROLL_IMPORT: 'Pembayaran Gaji Pegawai',
  MANUAL_ADJUSTMENT: 'Penyesuaian Kas Manual',
  REVERSAL: 'Koreksi / Jurnal Balik',
}

export const JOURNAL_SOURCE_TYPE_LABELS: Record<
  JournalEntryItem['sourceType'],
  string
> = {
  OPENING_BALANCE: 'Saldo Awal',
  CASH_INFLOW: 'Kas Masuk',
  CASH_OUTFLOW: 'Kas Keluar',
  CASH_TRANSFER: 'Pindah Kas',
  FUND_TRANSFER: 'Pindah Pos',
  BILL_ISSUE: 'Tagihan Santri',
  BILL_PAYMENT: 'Pembayaran Tagihan',
  BILL_WAIVER: 'Keringanan Tagihan',
  BILL_WRITEOFF: 'Penghapusan Tagihan',
  SAVINGS_DEPOSIT: 'Setoran Tabungan',
  SAVINGS_WITHDRAWAL: 'Penarikan Tabungan',
  ADMISSION_IMPORT: 'Impor PSB',
  PAYROLL_IMPORT: 'Impor Gaji',
  MANUAL_ADJUSTMENT: 'Penyesuaian Manual',
  REVERSAL: 'Jurnal Pembalik',
}

export const BUDGET_PLAN_STATUS_LABELS: Record<BudgetPlanStatus, string> = {
  DRAFT: 'Draf',
  APPROVED: 'Disetujui',
  SUPERSEDED: 'Digantikan',
}

export const ADMISSION_PAYMENT_STATUS_LABELS: Record<
  AdmissionPaymentStatus,
  string
> = {
  UNPAID: 'Belum Dibayar',
  PENDING: 'Menunggu Verifikasi',
  VERIFIED: 'Terverifikasi',
  REJECTED: 'Ditolak',
}

export const PAYROLL_RUN_KIND_LABELS: Record<PayrollRunKind, string> = {
  ORIGINAL: 'Gaji Utama',
  ADJUSTMENT: 'Penyesuaian',
}
