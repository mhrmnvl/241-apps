import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { refDebounced } from '@vueuse/core'
import {
  queryInt,
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { positionApi } from '../api/positionApi'
import type { CreatePositionInput, UpdatePositionInput } from '../types'

export const positionKeys = {
  all: ['positions'] as const,
  list: (params: { page: number; limit: number; search: string }) =>
    ['positions', 'list', params] as const,
  active: ['positions', 'active'] as const,
}

export function useActivePositions() {
  const { can } = useRoleGuard()
  return useQuery({
    enabled: computed(() => can('positions.read')),
    queryKey: positionKeys.active,
    queryFn: () => positionApi.listActiveAll(),
    staleTime: 5 * 60_000,
  })
}

export function usePositions() {
  const queryClient = useQueryClient()
  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())
  const search = useQueryState('search', queryString(''))
  const debouncedSearch = refDebounced(search, 300)

  const queryParams = computed(() => ({
    page: page.value,
    limit: pageSize.value,
    search: debouncedSearch.value.trim(),
  }))

  const listQuery = useQuery({
    queryKey: computed(() => positionKeys.list(queryParams.value)),
    queryFn: () =>
      positionApi.list({
        page: queryParams.value.page,
        limit: queryParams.value.limit,
        search: queryParams.value.search || undefined,
      }),
  })

  function invalidate() {
    void queryClient.invalidateQueries({ queryKey: positionKeys.all })
  }

  const createMutation = useMutation({
    mutationFn: (payload: CreatePositionInput) => positionApi.create(payload),
    onSuccess: invalidate,
  })

  const updateMutation = useMutation({
    mutationFn: (input: { id: string; data: UpdatePositionInput }) =>
      positionApi.update(input.id, input.data),
    onSuccess: invalidate,
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => positionApi.remove(id),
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
