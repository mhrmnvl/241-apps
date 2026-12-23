import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { circulationService } from '../services/circulationService'
import type { BorrowCopyInput, BorrowerType, ReturnByCodeInput } from '../types'

export function useCirculationDesk() {
  const queryClient = useQueryClient()
  const borrowerType = ref<BorrowerType>('STUDENT')
  const borrowerSearch = ref('')

  const borrowersQuery = useQuery({
    queryKey: ['library', 'ref-borrowers', borrowerType, borrowerSearch],
    queryFn: () =>
      circulationService.searchBorrowers({
        borrowerType: borrowerType.value,
        search: borrowerSearch.value.trim() || undefined,
        limit: 20,
      }),
  })

  async function invalidateCirculation() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ['library', 'loans'] }),
      queryClient.invalidateQueries({ queryKey: ['library', 'fines'] }),
      queryClient.invalidateQueries({ queryKey: ['library', 'titles'] }),
      queryClient.invalidateQueries({ queryKey: ['library', 'title'] }),
      queryClient.invalidateQueries({ queryKey: ['library', 'title-copies'] }),
      queryClient.invalidateQueries({
        queryKey: ['library', 'classroom-clearance'],
      }),
      queryClient.invalidateQueries({ queryKey: ['library', 'my-loans'] }),
      queryClient.invalidateQueries({ queryKey: ['library', 'my-fines'] }),
      queryClient.invalidateQueries({ queryKey: ['library', 'dashboard'] }),
    ])
  }

  const borrowMutation = useMutation({
    mutationFn: (payload: BorrowCopyInput) =>
      circulationService.borrow(payload),
    onSuccess: async (loan) => {
      toast.success(`Peminjaman "${loan.title}" (${loan.copyCode}) tercatat.`)
      await invalidateCirculation()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal mencatat peminjaman.'))
    },
  })

  const returnByCodeMutation = useMutation({
    mutationFn: (payload: ReturnByCodeInput) =>
      circulationService.returnByCode(payload),
    onSuccess: async (settled) => {
      toast.success(
        `Pengembalian "${settled.loan.title}" (${settled.loan.copyCode}) berhasil.`,
      )
      await invalidateCirculation()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal mencatat pengembalian.'))
    },
  })

  function lookupCopy(code: string) {
    return circulationService.lookupCopy(code)
  }

  return {
    borrowerType,
    borrowerSearch,
    borrowers: computed(() => borrowersQuery.data.value ?? []),
    borrowersPending: borrowersQuery.isPending,
    borrowMutation,
    returnByCodeMutation,
    lookupCopy,
  }
}
