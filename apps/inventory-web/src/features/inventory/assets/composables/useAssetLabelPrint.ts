import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, onScopeDispose, ref, watch } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import {
  queryInt,
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { usePersistentSelection } from '@/shared/selection'
import { assetService } from '../services/assetService'
import { ASSETS_QUERY_KEY } from './useAssets'
import type { AssetListQuery, InventoryAsset, LabelUnit } from '../types'

export function useAssetLabelPrint() {
  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())
  const keyword = useQueryState('keyword', queryString(''))
  const categoryId = useQueryState('categoryId', queryString('all'))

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

  watch([debouncedKeyword, categoryId, pageSize], () => {
    page.value = 1
  })

  const queryParams = computed<AssetListQuery>(() => ({
    page: page.value,
    limit: pageSize.value,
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

  const selectedUnits = computed<LabelUnit[]>(() =>
    selection.selectedItems.value.flatMap((asset) =>
      asset.units.map((unit) => ({
        id: unit.id,
        unitNumber: unit.unitNumber,
        assetName: asset.name,
      })),
    ),
  )

  return {
    page,
    pageSize,
    keyword,
    categoryId,
    assets,
    totalItems,
    isPending: listQuery.isPending,
    loadError,
    refetch: listQuery.refetch,
    selection,
    selectedUnits,
  }
}
