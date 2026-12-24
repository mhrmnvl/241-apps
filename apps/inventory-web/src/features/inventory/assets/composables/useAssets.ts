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
import { assetService } from '../services/assetService'
import type { AssetListQuery } from '../types'
import { queryKeys } from '@/shared/queryKeys'

export const ASSETS_QUERY_KEY = ['inventory', 'assets'] as const
export const ASSET_UNITS_QUERY_KEY = ['inventory', 'asset-units'] as const

export function useAssets() {
  const queryClient = useQueryClient()
  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())
  const keyword = useQueryState('keyword', queryString(''))
  const categoryId = useQueryState('categoryId', queryString('all'))
  const locationId = useQueryState('locationId', queryString('all'))
  const statusId = useQueryState('statusId', queryString('all'))
  const conditionId = useQueryState('conditionId', queryString('all'))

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

  watch(
    [debouncedKeyword, categoryId, locationId, statusId, conditionId, pageSize],
    () => {
      page.value = 1
    },
  )

  const queryParams = computed<AssetListQuery>(() => ({
    page: page.value,
    limit: pageSize.value,
    keyword: debouncedKeyword.value.trim() || undefined,
    categoryId: categoryId.value !== 'all' ? categoryId.value : undefined,
    locationId: locationId.value !== 'all' ? locationId.value : undefined,
    statusId: statusId.value !== 'all' ? statusId.value : undefined,
    conditionId: conditionId.value !== 'all' ? conditionId.value : undefined,
  }))

  const listQuery = useQuery({
    queryKey: computed(() => [...ASSETS_QUERY_KEY, queryParams.value]),
    queryFn: () => assetService.list(queryParams.value),
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => assetService.remove(id),
    onSuccess: async () => {
      toast.success('Data aset berhasil dihapus.')
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ASSETS_QUERY_KEY }),
        queryClient.invalidateQueries({ queryKey: ASSET_UNITS_QUERY_KEY }),
        queryClient.invalidateQueries({
          queryKey: queryKeys.dashboardAssets,
        }),
      ])
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menghapus data aset.'))
    },
  })

  const activeFiltersCount = computed(() => {
    let count = 0
    if (categoryId.value !== 'all') count += 1
    if (locationId.value !== 'all') count += 1
    if (statusId.value !== 'all') count += 1
    if (conditionId.value !== 'all') count += 1
    return count
  })

  function resetFilters() {
    categoryId.value = 'all'
    locationId.value = 'all'
    statusId.value = 'all'
    conditionId.value = 'all'
  }

  const assets = computed(() => listQuery.data.value?.data ?? [])
  const totalItems = computed(() => listQuery.data.value?.meta.total ?? 0)
  const loadError = computed(() =>
    listQuery.isError.value
      ? readServiceError(
          listQuery.error.value,
          'Gagal memuat daftar aset inventaris.',
        )
      : null,
  )

  return {
    page,
    pageSize,
    keyword,
    categoryId,
    locationId,
    statusId,
    conditionId,
    activeFiltersCount,
    resetFilters,
    assets,
    totalItems,
    isPending: listQuery.isPending,
    loadError,
    refetch: listQuery.refetch,
    deleteMutation,
  }
}
