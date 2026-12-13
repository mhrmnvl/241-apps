import type {
  DepositSavingsPayload,
  ListSavingsAccountsQuery,
  ListSavingsTransactionsQuery,
  StudentSavingsAccountItem,
  StudentSavingsAccountsMeta,
  StudentSavingsTransactionItem,
  StudentSavingsTransactionsMeta,
  VoidSavingsTransactionPayload,
  WithdrawSavingsPayload,
} from '../../shared/types'
import { savingsApi } from '../api/savingsApi'

export const savingsService = {
  listAccounts: (
    query?: ListSavingsAccountsQuery,
  ): Promise<{
    data: StudentSavingsAccountItem[]
    meta: StudentSavingsAccountsMeta
  }> => savingsApi.listAccounts(query),

  listTransactions: (
    userId: string,
    query?: ListSavingsTransactionsQuery,
  ): Promise<{
    data: StudentSavingsTransactionItem[]
    meta: StudentSavingsTransactionsMeta
  }> => savingsApi.listTransactions(userId, query),

  deposit: (
    payload: DepositSavingsPayload,
  ): Promise<StudentSavingsTransactionItem> => savingsApi.deposit(payload),

  withdraw: (
    payload: WithdrawSavingsPayload,
  ): Promise<StudentSavingsTransactionItem> => savingsApi.withdraw(payload),

  voidTransaction: (
    id: string,
    payload: VoidSavingsTransactionPayload,
  ): Promise<StudentSavingsTransactionItem> =>
    savingsApi.voidTransaction(id, payload),
}
