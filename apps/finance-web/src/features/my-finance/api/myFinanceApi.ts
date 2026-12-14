import {
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'
import {
  createTransferConfirmationFormData,
  financeClient,
  type CreateTransferConfirmationFormPayload,
} from '@/shared/api/clients'
import type {
  ListMeTransferConfirmationsQuery,
  MeBillsQuery,
  MePaymentsQuery,
  MeSavingsMeta,
  MeSavingsQuery,
  StudentSavingsTransactionItem,
} from '@/features/finance/shared/types'

export type CreateMeTransferConfirmationPayload =
  CreateTransferConfirmationFormPayload

export const myFinanceApi = {
  getSummary: () => unwrap(financeClient.GET('/me/finance/summary')),

  listBills: (query?: MeBillsQuery) =>
    unwrapPage(financeClient.GET('/me/finance/bills', { params: { query } })),

  listPayments: (query?: MePaymentsQuery) =>
    unwrapPage(
      financeClient.GET('/me/finance/payments', { params: { query } }),
    ),

  getPaymentReceipt: (id: string) =>
    unwrap(
      financeClient.GET('/me/finance/payments/{id}/receipt', {
        params: { path: { id } },
      }),
    ),

  getSavings: (query?: MeSavingsQuery) =>
    unwrapPage<StudentSavingsTransactionItem, MeSavingsMeta>(
      financeClient.GET('/me/finance/savings', { params: { query } }),
    ),

  listBankAccounts: () =>
    unwrap(financeClient.GET('/me/finance/bank-accounts')),

  listTransferConfirmations: (query?: ListMeTransferConfirmationsQuery) =>
    unwrapPage(
      financeClient.GET('/me/finance/transfer-confirmations', {
        params: { query },
      }),
    ),

  createTransferConfirmation: (payload: CreateMeTransferConfirmationPayload) =>
    unwrap(
      financeClient.POST(
        '/me/finance/transfer-confirmations',
        createTransferConfirmationFormData(payload),
      ),
    ),

  downloadTransferConfirmationProof: (id: string) =>
    unwrapBlob(
      financeClient.GET('/me/finance/transfer-confirmations/{id}/proof', {
        params: { path: { id } },
        parseAs: 'blob',
      }),
    ),
}
