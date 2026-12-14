import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { financeClient } from '@/shared/api/clients'
import type {
  AccountItem,
  CashAccountItem,
  CreateAccountPayload,
  CreateCashAccountPayload,
  UpdateAccountPayload,
  UpdateCashAccountPayload,
} from '../../shared/types'

export const accountsApi = {
  listAccounts: (query?: {
    type?: AccountItem['type']
    isPosting?: boolean
    isActive?: boolean
    search?: string
  }) => unwrap(financeClient.GET('/finance-accounts', { params: { query } })),

  createAccount: (body: CreateAccountPayload) =>
    unwrap(financeClient.POST('/finance-accounts', { body })),

  updateAccount: (id: string, body: UpdateAccountPayload) =>
    unwrap(
      financeClient.PATCH('/finance-accounts/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  setAccountStatus: (id: string, isActive: boolean) =>
    unwrap(
      financeClient.PATCH('/finance-accounts/{id}/status', {
        params: { path: { id } },
        body: { isActive },
      }),
    ),

  removeAccount: (id: string) =>
    unwrap(
      financeClient.DELETE('/finance-accounts/{id}', {
        params: { path: { id } },
      }),
    ),

  listCashAccounts: (query?: {
    type?: CashAccountItem['type']
    isActive?: boolean
  }) =>
    unwrap(financeClient.GET('/finance-cash-accounts', { params: { query } })),

  createCashAccount: (body: CreateCashAccountPayload) =>
    unwrap(financeClient.POST('/finance-cash-accounts', { body })),

  updateCashAccount: (id: string, body: UpdateCashAccountPayload) =>
    unwrap(
      financeClient.PATCH('/finance-cash-accounts/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  setCashAccountStatus: (id: string, isActive: boolean) =>
    unwrap(
      financeClient.PATCH('/finance-cash-accounts/{id}/status', {
        params: { path: { id } },
        body: { isActive },
      }),
    ),
}
