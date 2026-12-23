import { computed, ref, watch } from 'vue'
import { watchDebounced } from '@vueuse/core'
import {
  queryInt,
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import type { PaginatedReferenceQuery } from '../types'

export function usePaginatedReferenceParams() {
  const page = useQueryState('page', queryInt(1))
  const limit = useQueryState('limit', queryPageSize())
  const search = useQueryState('search', queryString(''))
  const searchInput = ref(search.value)

  watch(search, (next) => {
    if (next !== searchInput.value) searchInput.value = next
  })

  watchDebounced(
    searchInput,
    (next) => {
      const trimmed = next.trim()
      if (trimmed === search.value) return
      search.value = trimmed
      page.value = 1
    },
    { debounce: 400 },
  )

  const queryParams = computed<PaginatedReferenceQuery>(() => ({
    page: page.value,
    limit: limit.value,
    search: search.value || undefined,
    isActive: undefined,
  }))

  function setPage(next: number) {
    page.value = next
  }

  function setPageSize(next: number) {
    limit.value = next
    page.value = 1
  }

  return {
    page,
    limit,
    searchInput,
    queryParams,
    setPage,
    setPageSize,
  }
}
