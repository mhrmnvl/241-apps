import type {
  AdmissionPaymentStatus,
  BudgetPlanStatus,
  CashierDepositSourceType,
  CashierDepositStatus,
  CashTransactionItem,
  JournalEntryItem,
  StudentBillItem,
  StudentPaymentItem,
  StudentSavingsTransactionItem,
  TransferConfirmationStatus,
} from '../types'

export const CASH_TRANSACTION_STATUS_VARIANTS: Record<
  CashTransactionItem['status'],
  'secondary' | 'warning' | 'success' | 'destructive' | 'outline'
> = {
  DRAFT: 'secondary',
  PENDING_APPROVAL: 'warning',
  APPROVED: 'success',
  REJECTED: 'destructive',
  VOIDED: 'outline',
}

export const BILL_STATUS_VARIANTS: Record<
  StudentBillItem['status'],
  'info' | 'warning' | 'success' | 'secondary' | 'destructive' | 'outline'
> = {
  OPEN: 'info',
  PARTIAL: 'warning',
  PAID: 'success',
  WAIVED: 'secondary',
  WRITTEN_OFF: 'destructive',
  VOIDED: 'outline',
}

export const PAYMENT_STATUS_VARIANTS: Record<
  StudentPaymentItem['status'],
  'success' | 'outline'
> = {
  POSTED: 'success',
  VOIDED: 'outline',
}

export const TRANSFER_CONFIRMATION_STATUS_VARIANTS: Record<
  TransferConfirmationStatus,
  'warning' | 'success' | 'destructive'
> = {
  PENDING: 'warning',
  APPROVED: 'success',
  REJECTED: 'destructive',
}

export const CASHIER_DEPOSIT_STATUS_VARIANTS: Record<
  CashierDepositStatus,
  'secondary' | 'warning' | 'success' | 'destructive'
> = {
  DRAFT: 'secondary',
  SUBMITTED: 'warning',
  RECEIVED: 'success',
  REJECTED: 'destructive',
}

export const CASHIER_DEPOSIT_SOURCE_VARIANTS: Record<
  CashierDepositSourceType,
  'info' | 'success' | 'secondary'
> = {
  BILL_PAYMENT: 'info',
  SAVINGS_DEPOSIT: 'success',
  CASH_INFLOW: 'secondary',
}

export const SAVINGS_TX_TYPE_VARIANTS: Record<
  StudentSavingsTransactionItem['type'],
  'success' | 'destructive' | 'info'
> = {
  DEPOSIT: 'success',
  WITHDRAWAL: 'destructive',
  OPENING_BALANCE: 'info',
}

export const SAVINGS_TX_STATUS_VARIANTS: Record<
  StudentSavingsTransactionItem['status'],
  'success' | 'outline'
> = {
  POSTED: 'success',
  VOIDED: 'outline',
}

export const BUDGET_PLAN_STATUS_VARIANTS: Record<
  BudgetPlanStatus,
  'secondary' | 'success' | 'outline'
> = {
  DRAFT: 'secondary',
  APPROVED: 'success',
  SUPERSEDED: 'outline',
}

export const ADMISSION_PAYMENT_STATUS_VARIANTS: Record<
  AdmissionPaymentStatus,
  'outline' | 'secondary' | 'success' | 'destructive'
> = {
  UNPAID: 'outline',
  PENDING: 'secondary',
  VERIFIED: 'success',
  REJECTED: 'destructive',
}

export const SUBLEDGER_REVERSAL_BLOCKED_SOURCES = new Set<
  JournalEntryItem['sourceType']
>(['CASH_INFLOW', 'CASH_OUTFLOW', 'CASH_TRANSFER', 'FUND_TRANSFER'])
