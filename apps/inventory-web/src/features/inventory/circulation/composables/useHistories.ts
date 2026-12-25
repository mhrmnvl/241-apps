import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, watch } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import {
  queryInt,
  queryPageSize,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { circulationService } from '../services/circulationService'
import { HISTORIES_QUERY_KEY } from './useLoans'
import type { HistoryListQuery } from '../types'

export function useHistories() {
  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())

  watch(pageSize, () => {
    page.value = 1
  })

  const queryParams = computed<HistoryListQuery>(() => ({
    page: page.value,
    limit: pageSize.value,
  }))

  const listQuery = useQuery({
    queryKey: computed(() => [...HISTORIES_QUERY_KEY, queryParams.value]),
    queryFn: () => circulationService.listHistories(queryParams.value),
  })

  const histories = computed(() => listQuery.data.value?.data ?? [])
  const totalItems = computed(() => listQuery.data.value?.meta.total ?? 0)
  const loadError = computed(() =>
    listQuery.isError.value
      ? readServiceError(
          listQuery.error.value,
          'Gagal memuat riwayat sirkulasi.',
        )
      : null,
  )

  return {
    page,
    pageSize,
    histories,
    totalItems,
    isPending: listQuery.isPending,
    isFetching: listQuery.isFetching,
    loadError,
    refetch: listQuery.refetch,
  }
}
