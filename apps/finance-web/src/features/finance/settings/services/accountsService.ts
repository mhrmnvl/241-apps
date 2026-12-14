import { accountsApi } from '../api/accountsApi'
import type {
  AccountItem,
  CashAccountItem,
  CreateAccountPayload,
  CreateCashAccountPayload,
  UpdateAccountPayload,
  UpdateCashAccountPayload,
} from '../../shared/types'

export const accountsService = {
  listAccounts: (query?: {
    type?: AccountItem['type']
    isPosting?: boolean
    isActive?: boolean
    search?: string
  }): Promise<AccountItem[]> => accountsApi.listAccounts(query),

  createAccount: (payload: CreateAccountPayload): Promise<AccountItem> =>
    accountsApi.createAccount(payload),

  updateAccount: (
    id: string,
    payload: UpdateAccountPayload,
  ): Promise<AccountItem> => accountsApi.updateAccount(id, payload),

  setAccountStatus: (id: string, isActive: boolean): Promise<AccountItem> =>
    accountsApi.setAccountStatus(id, isActive),

  removeAccount: (id: string): Promise<void> =>
    accountsApi.removeAccount(id).then(() => undefined),

  listCashAccounts: (query?: {
    type?: CashAccountItem['type']
    isActive?: boolean
  }): Promise<CashAccountItem[]> => accountsApi.listCashAccounts(query),

  createCashAccount: (
    payload: CreateCashAccountPayload,
  ): Promise<CashAccountItem> => accountsApi.createCashAccount(payload),

  updateCashAccount: (
    id: string,
    payload: UpdateCashAccountPayload,
  ): Promise<CashAccountItem> => accountsApi.updateCashAccount(id, payload),

  setCashAccountStatus: (
    id: string,
    isActive: boolean,
  ): Promise<CashAccountItem> => accountsApi.setCashAccountStatus(id, isActive),
}
