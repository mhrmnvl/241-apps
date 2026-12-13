import {
  unwrap,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'
import { financeClient } from '@/shared/api/clients'
import type {
  DepositSavingsPayload,
  ListSavingsAccountsQuery,
  ListSavingsTransactionsQuery,
  VoidSavingsTransactionPayload,
  WithdrawSavingsPayload,
} from '../../shared/types'

export const savingsApi = {
  listAccounts: (query?: ListSavingsAccountsQuery) =>
    unwrapPage(financeClient.GET('/finance-savings', { params: { query } })),

  listTransactions: (userId: string, query?: ListSavingsTransactionsQuery) =>
    unwrapPage(
      financeClient.GET('/finance-savings/{userId}/transactions', {
        params: { path: { userId }, query },
      }),
    ),

  deposit: (body: DepositSavingsPayload) =>
    unwrap(financeClient.POST('/finance-savings/deposit', { body })),

  withdraw: (body: WithdrawSavingsPayload) =>
    unwrap(financeClient.POST('/finance-savings/withdraw', { body })),

  voidTransaction: (id: string, body: VoidSavingsTransactionPayload) =>
    unwrap(
      financeClient.POST('/finance-savings/transactions/{id}/void', {
        params: { path: { id } },
        body,
      }),
    ),
}
