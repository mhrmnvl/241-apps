import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch } from 'vue'
import { keepPreviousData, useQuery } from '@tanstack/vue-query'
import { watchDebounced } from '@vueuse/core'
import {
  queryInt,
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { auditLogsApi } from '../api/auditLogsApi'
import type { AuditLogQueryParams } from '../types'

export function useAuditLogs() {
  const page = useQueryState('page', queryInt(1))
  const limit = useQueryState('limit', queryPageSize())
  const search = useQueryState('search', queryString(''))
  const resource = useQueryState('resource', queryString(''))
  const action = useQueryState('action', queryString(''))

  const searchInput = ref(search.value)
  const resourceInput = ref(resource.value)
  const actionInput = ref(action.value)

  watch(search, (next) => {
    if (next !== searchInput.value) searchInput.value = next
  })
  watch(resource, (next) => {
    if (next !== resourceInput.value) resourceInput.value = next
  })
  watch(action, (next) => {
    if (next !== actionInput.value) actionInput.value = next
  })

  watchDebounced(
    [searchInput, resourceInput, actionInput],
    ([nextSearch, nextResource, nextAction]) => {
      const trimmedSearch = nextSearch.trim()
      const trimmedResource = nextResource.trim()
      const trimmedAction = nextAction.trim()
      const changed =
        trimmedSearch !== search.value ||
        trimmedResource !== resource.value ||
        trimmedAction !== action.value
      if (!changed) return
      search.value = trimmedSearch
      resource.value = trimmedResource
      action.value = trimmedAction
      page.value = 1
    },
    { debounce: 400 },
  )

  const queryParams = computed<AuditLogQueryParams>(() => ({
    page: page.value,
    limit: limit.value,
    search: search.value || undefined,
    resource: resource.value || undefined,
    action: action.value || undefined,
  }))

  const query = useQuery({
    queryKey: computed(() => ['admin', 'audit-logs', queryParams.value]),
    queryFn: () => auditLogsApi.list(queryParams.value),
    placeholderData: keepPreviousData,
  })

  function setPage(next: number) {
    page.value = next
  }

  function setPageSize(next: number) {
    limit.value = next
    page.value = 1
  }

  function resetFilters() {
    searchInput.value = ''
    resourceInput.value = ''
    actionInput.value = ''
    search.value = ''
    resource.value = ''
    action.value = ''
    page.value = 1
    limit.value = PAGINATION.DEFAULT_PAGE_SIZE
  }

  return {
    page,
    limit,
    searchInput,
    resourceInput,
    actionInput,
    logs: computed(() => query.data.value?.data ?? []),
    totalItems: computed(() => query.data.value?.meta.total ?? 0),
    isLoading: computed(() => query.isPending.value),
    isFetching: query.isFetching,
    errorMessage: computed(() =>
      query.isError.value
        ? readServiceError(
            query.error.value,
            'Terjadi kesalahan saat mengambil daftar log aktivitas.',
          )
        : null,
    ),
    refetch: () => query.refetch(),
    setPage,
    setPageSize,
    resetFilters,
  }
}
