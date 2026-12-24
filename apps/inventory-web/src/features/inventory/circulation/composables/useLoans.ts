import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, onScopeDispose, ref, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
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
  const keyword = useQueryState('keyword', queryString(''))

  const debouncedKeyword = ref(keyword.value)
  let timer: ReturnType<typeof setTimeout> | undefined
  watch(keyword, (value) => {
    if (timer) clearTimeout(timer)
    timer = setTimeout(() => {
      debouncedKeyword.value = value
    }, 350)
  })
  onScopeDispose(() => {
    if (timer) clearTimeout(timer)
  })

  watch([debouncedKeyword, pageSize], () => {
    page.value = 1
  })

  const queryParams = computed<LoanListQuery>(() => ({
    page: page.value,
    limit: pageSize.value,
    keyword: debouncedKeyword.value.trim() || undefined,
  }))

  const listQuery = useQuery({
    queryKey: computed(() => [...LOANS_QUERY_KEY, queryParams.value]),
    queryFn: () => circulationService.listLoans(queryParams.value),
  })

  const returnMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: ReturnLoanInput }) =>
      circulationService.returnLoan(id, data),
    onSuccess: async () => {
      toast.success('Pengembalian aset berhasil diproses.')
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: LOANS_QUERY_KEY }),
        queryClient.invalidateQueries({ queryKey: HISTORIES_QUERY_KEY }),
        queryClient.invalidateQueries({ queryKey: ASSETS_QUERY_KEY }),
        queryClient.invalidateQueries({ queryKey: ASSET_UNITS_QUERY_KEY }),
        queryClient.invalidateQueries({ queryKey: queryKeys.approvals }),
        queryClient.invalidateQueries({ queryKey: queryKeys.dashboard }),
      ])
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
    keyword,
    loans,
    totalItems,
    isPending: listQuery.isPending,
    loadError,
    refetch: listQuery.refetch,
    returnMutation,
  }
}
