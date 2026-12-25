import { formatMonthYear } from '@mts241alikhlash/web-shared/utils/format'
import type {
  ListMeTransferConfirmationsQuery,
  MeBankAccountItem,
  MeBillsQuery,
  MeFinanceSummary,
  MePaymentsQuery,
  MeSavingsMeta,
  MeSavingsQuery,
  PaginatedResult,
  PaymentReceiptItem,
  StudentBillItem,
  StudentPaymentItem,
  StudentSavingsTransactionItem,
  TransferConfirmationItem,
} from '@/features/finance/shared/types'
import {
  type CreateMeTransferConfirmationPayload,
  myFinanceApi,
} from '../api/myFinanceApi'

export function formatMyBillPeriod(bill: StudentBillItem): string {
  if (bill.periodYear && bill.periodMonth) {
    return formatMonthYear(bill.periodYear, bill.periodMonth)
  }
  if (bill.isOpeningBalance) return 'Saldo Awal'
  if (bill.feePackageId) return 'Paket PPDB'
  return 'Tagihan Reguler'
}

export const myFinanceService = {
  getSummary: (): Promise<MeFinanceSummary> => myFinanceApi.getSummary(),

  listBills: (
    query?: MeBillsQuery,
  ): Promise<PaginatedResult<StudentBillItem>> => myFinanceApi.listBills(query),

  listPayments: (
    query?: MePaymentsQuery,
  ): Promise<PaginatedResult<StudentPaymentItem>> =>
    myFinanceApi.listPayments(query),

  getPaymentReceipt: (id: string): Promise<PaymentReceiptItem> =>
    myFinanceApi.getPaymentReceipt(id),

  getSavings: (
    query?: MeSavingsQuery,
  ): Promise<{
    data: StudentSavingsTransactionItem[]
    meta: PaginatedResult<StudentSavingsTransactionItem>['meta'] & MeSavingsMeta
  }> => myFinanceApi.getSavings(query),

  listBankAccounts: (): Promise<MeBankAccountItem[]> =>
    myFinanceApi.listBankAccounts(),

  listTransferConfirmations: (
    query?: ListMeTransferConfirmationsQuery,
  ): Promise<PaginatedResult<TransferConfirmationItem>> =>
    myFinanceApi.listTransferConfirmations(query),

  createTransferConfirmation: (
    payload: CreateMeTransferConfirmationPayload,
  ): Promise<TransferConfirmationItem> =>
    myFinanceApi.createTransferConfirmation(payload),

  downloadTransferConfirmationProof: (id: string): Promise<Blob> =>
    myFinanceApi.downloadTransferConfirmationProof(id),
}
