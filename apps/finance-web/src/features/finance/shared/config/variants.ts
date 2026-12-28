import type { BadgeVariant } from '@mts241alikhlash/ui/badge'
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
  BadgeVariant
> = {
  DRAFT: 'secondary',
  PENDING_APPROVAL: 'warning',
  APPROVED: 'success',
  REJECTED: 'destructive',
  VOIDED: 'secondary',
}

export const BILL_STATUS_VARIANTS: Record<
  StudentBillItem['status'],
  BadgeVariant
> = {
  OPEN: 'warning',
  PARTIAL: 'info',
  PAID: 'success',
  WAIVED: 'secondary',
  WRITTEN_OFF: 'destructive',
  VOIDED: 'secondary',
}

export const PAYMENT_STATUS_VARIANTS: Record<
  StudentPaymentItem['status'],
  BadgeVariant
> = {
  POSTED: 'success',
  VOIDED: 'secondary',
}

export const TRANSFER_CONFIRMATION_STATUS_VARIANTS: Record<
  TransferConfirmationStatus,
  BadgeVariant
> = {
  PENDING: 'warning',
  APPROVED: 'success',
  REJECTED: 'destructive',
}

export const CASHIER_DEPOSIT_STATUS_VARIANTS: Record<
  CashierDepositStatus,
  BadgeVariant
> = {
  DRAFT: 'secondary',
  SUBMITTED: 'warning',
  RECEIVED: 'success',
  REJECTED: 'destructive',
}

export const CASHIER_DEPOSIT_SOURCE_VARIANTS: Record<
  CashierDepositSourceType,
  BadgeVariant
> = {
  BILL_PAYMENT: 'info',
  SAVINGS_DEPOSIT: 'success',
  CASH_INFLOW: 'secondary',
}

export const SAVINGS_TX_TYPE_VARIANTS: Record<
  StudentSavingsTransactionItem['type'],
  BadgeVariant
> = {
  DEPOSIT: 'success',
  WITHDRAWAL: 'destructive',
  OPENING_BALANCE: 'info',
}

export const SAVINGS_TX_STATUS_VARIANTS: Record<
  StudentSavingsTransactionItem['status'],
  BadgeVariant
> = {
  POSTED: 'success',
  VOIDED: 'secondary',
}

export const BUDGET_PLAN_STATUS_VARIANTS: Record<
  BudgetPlanStatus,
  BadgeVariant
> = {
  DRAFT: 'secondary',
  APPROVED: 'success',
  SUPERSEDED: 'secondary',
}

export const ADMISSION_PAYMENT_STATUS_VARIANTS: Record<
  AdmissionPaymentStatus,
  BadgeVariant
> = {
  UNPAID: 'secondary',
  PENDING: 'warning',
  VERIFIED: 'success',
  REJECTED: 'destructive',
}

export const SUBLEDGER_REVERSAL_BLOCKED_SOURCES = new Set<
  JournalEntryItem['sourceType']
>(['CASH_INFLOW', 'CASH_OUTFLOW', 'CASH_TRANSFER', 'FUND_TRANSFER'])
