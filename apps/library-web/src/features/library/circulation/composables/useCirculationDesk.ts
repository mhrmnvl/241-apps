import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { circulationService } from '../services/circulationService'
import type { BorrowCopyInput, BorrowerType, ReturnByCodeInput } from '../types'
import { queryKeys } from '@/shared/queryKeys'

export function useCirculationDesk() {
  const queryClient = useQueryClient()
  const borrowerType = ref<BorrowerType>('STUDENT')
  const borrowerSearch = ref('')

  const borrowersQuery = useQuery({
    queryKey: queryKeys.refBorrowers(borrowerType, borrowerSearch),
    queryFn: () =>
      circulationService.searchBorrowers({
        borrowerType: borrowerType.value,
        search: borrowerSearch.value.trim() || undefined,
        limit: 20,
      }),
  })

  async function invalidateCirculation() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: queryKeys.loans }),
      queryClient.invalidateQueries({ queryKey: queryKeys.fines }),
      queryClient.invalidateQueries({ queryKey: queryKeys.titles }),
      queryClient.invalidateQueries({ queryKey: queryKeys.title }),
      queryClient.invalidateQueries({ queryKey: queryKeys.titleCopies }),
      queryClient.invalidateQueries({
        queryKey: queryKeys.classroomClearance,
      }),
      queryClient.invalidateQueries({ queryKey: queryKeys.myLoans }),
      queryClient.invalidateQueries({ queryKey: queryKeys.myFines }),
      queryClient.invalidateQueries({ queryKey: queryKeys.dashboard }),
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
