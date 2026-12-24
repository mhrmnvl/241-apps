import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import type {
  CreateAccountPayload,
  CreateCashAccountPayload,
  UpdateAccountPayload,
  UpdateCashAccountPayload,
} from '../../shared/types'
import { accountsService } from '../services/accountsService'
import { queryKeys } from '@/shared/queryKeys'

export function useAccountsSettings() {
  const queryClient = useQueryClient()

  const accountsQuery = useQuery({
    queryKey: queryKeys.accounts,
    queryFn: () => accountsService.listAccounts(),
  })

  const cashAccountsQuery = useQuery({
    queryKey: queryKeys.cashAccounts,
    queryFn: () => accountsService.listCashAccounts(),
  })

  async function invalidateAll() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: queryKeys.accounts }),
      queryClient.invalidateQueries({ queryKey: queryKeys.cashAccounts }),
      queryClient.invalidateQueries({ queryKey: queryKeys.dashboard }),
    ])
  }

  const createAccountMutation = useMutation({
    mutationFn: (payload: CreateAccountPayload) =>
      accountsService.createAccount(payload),
    onSuccess: async (created) => {
      toast.success(`Akun "${created.code} - ${created.name}" ditambahkan.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menambahkan akun COA.'))
    },
  })

  const updateAccountMutation = useMutation({
    mutationFn: ({
      id,
      payload,
    }: {
      id: string
      payload: UpdateAccountPayload
    }) => accountsService.updateAccount(id, payload),
    onSuccess: async (updated) => {
      toast.success(`Akun "${updated.code} - ${updated.name}" diperbarui.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memperbarui akun COA.'))
    },
  })

  const setAccountStatusMutation = useMutation({
    mutationFn: ({ id, isActive }: { id: string; isActive: boolean }) =>
      accountsService.setAccountStatus(id, isActive),
    onSuccess: async (updated) => {
      toast.success(
        updated.isActive
          ? `Akun "${updated.code}" diaktifkan.`
          : `Akun "${updated.code}" dinonaktifkan.`,
      )
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal mengubah status akun.'))
    },
  })

  const removeAccountMutation = useMutation({
    mutationFn: (id: string) => accountsService.removeAccount(id),
    onSuccess: async () => {
      toast.success('Akun COA berhasil dihapus.')
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menghapus akun COA.'))
    },
  })

  const createCashAccountMutation = useMutation({
    mutationFn: (payload: CreateCashAccountPayload) =>
      accountsService.createCashAccount(payload),
    onSuccess: async (created) => {
      toast.success(`Akun kas "${created.name}" berhasil ditambahkan.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menambahkan akun kas.'))
    },
  })

  const updateCashAccountMutation = useMutation({
    mutationFn: ({
      id,
      payload,
    }: {
      id: string
      payload: UpdateCashAccountPayload
    }) => accountsService.updateCashAccount(id, payload),
    onSuccess: async (updated) => {
      toast.success(`Akun kas "${updated.name}" berhasil diperbarui.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memperbarui akun kas.'))
    },
  })

  const setCashAccountStatusMutation = useMutation({
    mutationFn: ({ id, isActive }: { id: string; isActive: boolean }) =>
      accountsService.setCashAccountStatus(id, isActive),
    onSuccess: async (updated) => {
      toast.success(
        updated.isActive
          ? `Akun kas "${updated.name}" diaktifkan.`
          : `Akun kas "${updated.name}" dinonaktifkan.`,
      )
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal mengubah status akun kas.'))
    },
  })

  return {
    accounts: computed(() => accountsQuery.data.value ?? []),
    accountsPending: accountsQuery.isPending,
    accountsError: accountsQuery.isError,
    refetchAccounts: accountsQuery.refetch,
    cashAccounts: computed(() => cashAccountsQuery.data.value ?? []),
    cashAccountsPending: cashAccountsQuery.isPending,
    cashAccountsError: cashAccountsQuery.isError,
    refetchCashAccounts: cashAccountsQuery.refetch,
    createAccountMutation,
    updateAccountMutation,
    setAccountStatusMutation,
    removeAccountMutation,
    createCashAccountMutation,
    updateCashAccountMutation,
    setCashAccountStatusMutation,
  }
}
