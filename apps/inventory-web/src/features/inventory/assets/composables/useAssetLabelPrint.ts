import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
import { useMutation, useQuery } from '@tanstack/vue-query'
import { refDebounced } from '@vueuse/core'
import {
  queryInt,
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { toast } from 'vue-sonner'
import { usePersistentSelection } from '@/shared/selection'
import { assetService } from '../services/assetService'
import { ASSETS_QUERY_KEY } from './useAssets'
import type { AssetListQuery, InventoryAsset, LabelUnit } from '../types'

export function useAssetLabelPrint() {
  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())
  const keyword = useQueryState('keyword', queryString(''))
  const categoryId = useQueryState('categoryId', queryString('all'))

  const debouncedKeyword = refDebounced(keyword, 350)

  watch([debouncedKeyword, categoryId, pageSize], () => {
    page.value = 1
  })

  const queryParams = computed<AssetListQuery>(() => ({
    page: page.value,
    limit: pageSize.value,
    includeUnits: false,
    keyword: debouncedKeyword.value.trim() || undefined,
    categoryId: categoryId.value !== 'all' ? categoryId.value : undefined,
  }))

  const listQuery = useQuery({
    queryKey: computed(() => [
      ...ASSETS_QUERY_KEY,
      'label-print',
      queryParams.value,
    ]),
    queryFn: () => assetService.list(queryParams.value),
  })

  const selection = usePersistentSelection<InventoryAsset>()

  const assets = computed(() => listQuery.data.value?.data ?? [])
  const totalItems = computed(() => listQuery.data.value?.meta.total ?? 0)
  const loadError = computed(() =>
    listQuery.isError.value
      ? readServiceError(
          listQuery.error.value,
          'Gagal memuat daftar aset untuk cetak label.',
        )
      : null,
  )

  const selectedUnitCount = computed(() =>
    selection.selectedItems.value.reduce(
      (total, asset) => total + asset._count.units,
      0,
    ),
  )

  const labelUnits = ref<LabelUnit[]>([])
  const loadLabelsMutation = useMutation({
    mutationFn: () =>
      Promise.all(
        selection.selectedItems.value.map(({ id }) => assetService.getById(id)),
      ),
    onSuccess: (selectedAssets) => {
      labelUnits.value = selectedAssets.flatMap((asset) =>
        asset.units.map((unit) => ({
          id: unit.id,
          unitNumber: unit.unitNumber,
          assetName: asset.name,
        })),
      )
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memuat unit untuk dicetak.'))
    },
  })

  return {
    page,
    pageSize,
    keyword,
    categoryId,
    assets,
    totalItems,
    isPending: listQuery.isPending,
    isFetching: listQuery.isFetching,
    loadError,
    refetch: listQuery.refetch,
    selection,
    selectedUnitCount,
    labelUnits,
    loadLabelsMutation,
  }
}
