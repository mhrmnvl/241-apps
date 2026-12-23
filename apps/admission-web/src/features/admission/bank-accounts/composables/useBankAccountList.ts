import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { admissionKeys } from '../../shared/queryKeys'
import {
  createBankAccount,
  deleteBankAccount,
  listBankAccounts,
  updateBankAccount,
} from '../api/bankAccountApi'
import type { BankAccountFormPayload } from '../types'

export function useBankAccountList() {
  const queryClient = useQueryClient()

  const accountsQuery = useQuery({
    queryKey: admissionKeys.bankAccounts.all,
    queryFn: listBankAccounts,
  })

  function invalidate(): Promise<void> {
    return queryClient.invalidateQueries({
      queryKey: admissionKeys.bankAccounts.all,
    })
  }

  const saveMutation = useMutation({
    mutationFn: async (input: {
      id: string | null
      payload: BankAccountFormPayload
    }) =>
      input.id
        ? updateBankAccount(input.id, input.payload)
        : createBankAccount(input.payload),
    onSuccess: async (_data, input) => {
      await invalidate()
      toast.success(
        input.id
          ? 'Rekening berhasil diperbarui.'
          : 'Rekening berhasil ditambahkan.',
      )
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menyimpan rekening.'))
    },
  })

  const deleteMutation = useMutation({
    mutationFn: deleteBankAccount,
    onSuccess: async () => {
      await invalidate()
      toast.success('Rekening berhasil dihapus.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menghapus rekening.'))
    },
  })

  return {
    accountsQuery,
    saveAccount: (id: string | null, payload: BankAccountFormPayload) =>
      saveMutation.mutateAsync({ id, payload }),
    isSaving: saveMutation.isPending,
    removeAccount: (id: string) => deleteMutation.mutateAsync(id),
    isDeleting: deleteMutation.isPending,
  }
}
