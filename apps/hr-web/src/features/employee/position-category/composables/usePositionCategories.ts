import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { refDebounced } from '@vueuse/core'
import {
  queryInt,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { clampPageLimit } from '@/shared/table'
import { positionCategoryApi } from '../api/positionCategoryApi'
import type {
  CreatePositionCategoryInput,
  UpdatePositionCategoryInput,
} from '../types'

export const positionCategoryKeys = {
  all: ['position-categories'] as const,
  list: (params: { page: number; limit: number; search: string }) =>
    ['position-categories', 'list', params] as const,
  dropdown: ['position-categories', 'all'] as const,
}

export function useAllPositionCategories() {
  return useQuery({
    queryKey: positionCategoryKeys.dropdown,
    queryFn: () => positionCategoryApi.listAll(),
    staleTime: 5 * 60_000,
  })
}

export function usePositionCategories() {
  const queryClient = useQueryClient()
  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryInt(10))
  const search = useQueryState('search', queryString(''))
  const debouncedSearch = refDebounced(search, 300)

  const queryParams = computed(() => ({
    page: page.value,
    limit: clampPageLimit(pageSize.value),
    search: debouncedSearch.value.trim(),
  }))

  const listQuery = useQuery({
    queryKey: computed(() => positionCategoryKeys.list(queryParams.value)),
    queryFn: () =>
      positionCategoryApi.list({
        page: queryParams.value.page,
        limit: queryParams.value.limit,
        search: queryParams.value.search || undefined,
      }),
  })

  function invalidate() {
    void queryClient.invalidateQueries({ queryKey: positionCategoryKeys.all })
  }

  const createMutation = useMutation({
    mutationFn: (payload: CreatePositionCategoryInput) =>
      positionCategoryApi.create(payload),
    onSuccess: invalidate,
  })

  const updateMutation = useMutation({
    mutationFn: (input: { id: string; data: UpdatePositionCategoryInput }) =>
      positionCategoryApi.update(input.id, input.data),
    onSuccess: invalidate,
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => positionCategoryApi.remove(id),
    onSuccess: invalidate,
  })

  return {
    page,
    pageSize,
    search,
    listQuery,
    createMutation,
    updateMutation,
    deleteMutation,
  }
}
