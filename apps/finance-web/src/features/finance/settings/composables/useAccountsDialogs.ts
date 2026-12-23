import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref } from 'vue'
import type {
  AccountItem,
  CashAccountItem,
  CreateAccountPayload,
  CreateCashAccountPayload,
  UpdateAccountPayload,
  UpdateCashAccountPayload,
} from '../../shared/types'

interface AccountsDialogMutations {
  createAccount: (payload: CreateAccountPayload) => Promise<AccountItem>
  updateAccount: (args: {
    id: string
    payload: UpdateAccountPayload
  }) => Promise<AccountItem>
  createCashAccount: (
    payload: CreateCashAccountPayload,
  ) => Promise<CashAccountItem>
  updateCashAccount: (args: {
    id: string
    payload: UpdateCashAccountPayload
  }) => Promise<CashAccountItem>
}

export function useAccountsDialogs(mutations: AccountsDialogMutations) {
  const accountDialogOpen = ref(false)
  const editingAccount = ref<AccountItem | null>(null)
  const accountError = ref<string | null>(null)

  const cashDialogOpen = ref(false)
  const editingCash = ref<CashAccountItem | null>(null)
  const cashError = ref<string | null>(null)

  function openCreateAccount() {
    editingAccount.value = null
    accountError.value = null
    accountDialogOpen.value = true
  }

  function openEditAccount(account: AccountItem) {
    editingAccount.value = account
    accountError.value = null
    accountDialogOpen.value = true
  }

  async function handleCreateAccount(payload: CreateAccountPayload) {
    accountError.value = null
    try {
      await mutations.createAccount(payload)
      accountDialogOpen.value = false
    } catch (error: unknown) {
      accountError.value = readServiceError(
        error,
        'Gagal menambahkan akun COA.',
      )
    }
  }

  async function handleUpdateAccount(payload: {
    id: string
    data: UpdateAccountPayload
  }) {
    accountError.value = null
    try {
      await mutations.updateAccount({ id: payload.id, payload: payload.data })
      accountDialogOpen.value = false
    } catch (error: unknown) {
      accountError.value = readServiceError(
        error,
        'Gagal memperbarui akun COA.',
      )
    }
  }

  function openCreateCashAccount() {
    editingCash.value = null
    cashError.value = null
    cashDialogOpen.value = true
  }

  function openEditCashAccount(cashAccount: CashAccountItem) {
    editingCash.value = cashAccount
    cashError.value = null
    cashDialogOpen.value = true
  }

  async function handleCreateCashAccount(payload: CreateCashAccountPayload) {
    cashError.value = null
    try {
      await mutations.createCashAccount(payload)
      cashDialogOpen.value = false
    } catch (error: unknown) {
      cashError.value = readServiceError(
        error,
        'Gagal menambahkan akun kas.',
      )
    }
  }

  async function handleUpdateCashAccount(payload: {
    id: string
    data: UpdateCashAccountPayload
  }) {
    cashError.value = null
    try {
      await mutations.updateCashAccount({
        id: payload.id,
        payload: payload.data,
      })
      cashDialogOpen.value = false
    } catch (error: unknown) {
      cashError.value = readServiceError(
        error,
        'Gagal memperbarui akun kas.',
      )
    }
  }

  return {
    accountDialogOpen,
    editingAccount,
    accountError,
    cashDialogOpen,
    editingCash,
    cashError,
    openCreateAccount,
    openEditAccount,
    handleCreateAccount,
    handleUpdateAccount,
    openCreateCashAccount,
    openEditCashAccount,
    handleCreateCashAccount,
    handleUpdateCashAccount,
  }
}
