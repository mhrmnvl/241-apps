import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { refDebounced } from '@vueuse/core'
import {
  queryInt,
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { toast } from 'vue-sonner'
import {
  ASSETS_QUERY_KEY,
  ASSET_UNITS_QUERY_KEY,
} from '../../assets/composables/useAssets'
import { circulationService } from '../services/circulationService'
import type { LoanListQuery, ReturnLoanInput } from '../types'
import { queryKeys } from '@/shared/queryKeys'

export const LOANS_QUERY_KEY = ['inventory', 'loans'] as const
export const HISTORIES_QUERY_KEY = ['inventory', 'histories'] as const

export function useLoans() {
  const queryClient = useQueryClient()
  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())
  const search = useQueryState('search', queryString(''))

  const debouncedSearch = refDebounced(search, 350)

  watch([debouncedSearch, pageSize], () => {
    page.value = 1
  })

  const queryParams = computed<LoanListQuery>(() => ({
    page: page.value,
    limit: pageSize.value,
    search: debouncedSearch.value.trim() || undefined,
  }))

  const listQuery = useQuery({
    queryKey: computed(() => [...LOANS_QUERY_KEY, queryParams.value]),
    queryFn: () => circulationService.listLoans(queryParams.value),
  })

  const refreshAfterChange = () =>
    Promise.all(
      [
        LOANS_QUERY_KEY,
        HISTORIES_QUERY_KEY,
        ASSETS_QUERY_KEY,
        ASSET_UNITS_QUERY_KEY,
        queryKeys.approvals,
        queryKeys.dashboard,
      ].map((queryKey) => queryClient.invalidateQueries({ queryKey })),
    )

  const cancelMutation = useMutation({
    mutationFn: (id: string) => circulationService.cancelLoan(id),
    onSuccess: () => {
      toast.success('Pengajuan peminjaman dibatalkan.')
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal membatalkan peminjaman.'))
    },
    onSettled: refreshAfterChange,
  })

  const returnMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: ReturnLoanInput }) =>
      circulationService.returnLoan(id, data),
    onSuccess: async () => {
      toast.success('Pengembalian aset berhasil diproses.')
      await refreshAfterChange()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memproses pengembalian.'))
    },
  })

  const loans = computed(() => listQuery.data.value?.data ?? [])
  const totalItems = computed(() => listQuery.data.value?.meta.total ?? 0)
  const loadError = computed(() =>
    listQuery.isError.value
      ? readServiceError(listQuery.error.value, 'Gagal memuat data peminjaman.')
      : null,
  )

  return {
    page,
    pageSize,
    search,
    loans,
    totalItems,
    isPending: listQuery.isPending,
    isFetching: listQuery.isFetching,
    loadError,
    refetch: listQuery.refetch,
    cancelMutation,
    returnMutation,
  }
}
