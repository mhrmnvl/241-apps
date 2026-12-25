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
import { assetService } from '../services/assetService'
import type { AssetListQuery } from '../types'
import { queryKeys } from '@/shared/queryKeys'

export const ASSETS_QUERY_KEY = ['inventory', 'assets'] as const
export const ASSET_UNITS_QUERY_KEY = ['inventory', 'asset-units'] as const

export function useAssets() {
  const queryClient = useQueryClient()
  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())
  const search = useQueryState('search', queryString(''))
  const categoryId = useQueryState('categoryId', queryString('all'))
  const locationId = useQueryState('locationId', queryString('all'))
  const statusId = useQueryState('statusId', queryString('all'))
  const conditionId = useQueryState('conditionId', queryString('all'))

  const debouncedSearch = refDebounced(search, 350)

  watch(
    [debouncedSearch, categoryId, locationId, statusId, conditionId, pageSize],
    () => {
      page.value = 1
    },
  )

  const queryParams = computed<AssetListQuery>(() => ({
    page: page.value,
    limit: pageSize.value,
    includeUnits: false,
    search: debouncedSearch.value.trim() || undefined,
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
    search,
    categoryId,
    locationId,
    statusId,
    conditionId,
    assets,
    totalItems,
    isPending: listQuery.isPending,
    isFetching: listQuery.isFetching,
    loadError,
    refetch: listQuery.refetch,
    deleteMutation,
  }
}
