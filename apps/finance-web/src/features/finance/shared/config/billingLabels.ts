import type {
  ArrearsStudentStatus,
  BillAdjustmentItem,
  CashierDepositSourceType,
  CashierDepositStatus,
  FeeTypeItem,
  StudentBillItem,
  StudentFeeConcessionItem,
  StudentPaymentItem,
  StudentSavingsTransactionItem,
  TransferConfirmationStatus,
} from '../types'

export const BILLING_CYCLE_LABELS: Record<FeeTypeItem['billingCycle'], string> =
  {
    MONTHLY: 'Bulanan',
    SEMESTER: 'Semester',
    ONE_TIME: 'Sekali Bayar',
  }

export const DISCOUNT_TYPE_LABELS: Record<
  StudentFeeConcessionItem['discountType'],
  string
> = {
  PERCENTAGE: 'Persentase (%)',
  FIXED_AMOUNT: 'Nominal Tetap (Rp)',
}

export const PAYER_KIND_LABELS: Record<StudentBillItem['payerKind'], string> = {
  STUDENT: 'Santri Aktif',
  APPLICANT: 'Pendaftar PSB',
}

const payerKindKeys = Object.keys(
  PAYER_KIND_LABELS,
) as StudentBillItem['payerKind'][]

export const PAYER_KIND_VALUES = payerKindKeys as [
  StudentBillItem['payerKind'],
  ...StudentBillItem['payerKind'][],
]

export const PAYER_KINDS = Object.fromEntries(
  payerKindKeys.map((key) => [key, key]),
) as Record<StudentBillItem['payerKind'], StudentBillItem['payerKind']>

export const BILL_STATUS_LABELS: Record<StudentBillItem['status'], string> = {
  OPEN: 'Belum Lunas',
  PARTIAL: 'Dicicil',
  PAID: 'Lunas',
  WAIVED: 'Dibebaskan',
  WRITTEN_OFF: 'Dihapusbukukan',
  VOIDED: 'Dibatalkan',
}

export const BILL_ADJUSTMENT_KIND_LABELS: Record<
  BillAdjustmentItem['kind'],
  string
> = {
  WAIVER: 'Potongan / Keringanan',
  WRITEOFF: 'Hapus Buku Piutang',
}

export const PAYMENT_METHOD_LABELS: Record<
  StudentPaymentItem['paymentMethod'],
  string
> = {
  CASH: 'Tunai',
  TRANSFER: 'Transfer Bank',
}

const paymentMethodKeys = Object.keys(
  PAYMENT_METHOD_LABELS,
) as StudentPaymentItem['paymentMethod'][]

export const PAYMENT_METHOD_VALUES = paymentMethodKeys as [
  StudentPaymentItem['paymentMethod'],
  ...StudentPaymentItem['paymentMethod'][],
]

export const PAYMENT_STATUS_LABELS: Record<
  StudentPaymentItem['status'],
  string
> = {
  POSTED: 'Diposting',
  VOIDED: 'Dibatalkan',
}

export const TRANSFER_CONFIRMATION_STATUS_LABELS: Record<
  TransferConfirmationStatus,
  string
> = {
  PENDING: 'Menunggu',
  APPROVED: 'Diterima',
  REJECTED: 'Ditolak',
}

export const CASHIER_DEPOSIT_STATUS_LABELS: Record<
  CashierDepositStatus,
  string
> = {
  DRAFT: 'Draf',
  SUBMITTED: 'Diajukan',
  RECEIVED: 'Diterima',
  REJECTED: 'Ditolak',
}

export const CASHIER_DEPOSIT_SOURCE_LABELS: Record<
  CashierDepositSourceType,
  string
> = {
  BILL_PAYMENT: 'Pembayaran Tagihan',
  SAVINGS_DEPOSIT: 'Tabungan Tunai',
  CASH_INFLOW: 'Kas Masuk Lain',
}

export const CASHIER_DEPOSIT_SOURCE_SHORT_LABELS: Record<
  CashierDepositSourceType,
  string
> = {
  BILL_PAYMENT: 'Tagihan',
  SAVINGS_DEPOSIT: 'Tabungan',
  CASH_INFLOW: 'Kas Masuk',
}

export const ARREARS_STUDENT_STATUS_LABELS: Record<
  ArrearsStudentStatus,
  string
> = {
  ACTIVE: 'Santri Aktif',
  GRADUATED: 'Alumni',
  TRANSFERRED: 'Pindah',
  DROPPED: 'Keluar',
}

export const SAVINGS_TX_TYPE_LABELS: Record<
  StudentSavingsTransactionItem['type'],
  string
> = {
  DEPOSIT: 'Setoran',
  WITHDRAWAL: 'Penarikan',
  OPENING_BALANCE: 'Saldo Awal',
}

export const SAVINGS_TX_STATUS_LABELS: Record<
  StudentSavingsTransactionItem['status'],
  string
> = {
  POSTED: 'Diposting',
  VOIDED: 'Dibatalkan',
}
