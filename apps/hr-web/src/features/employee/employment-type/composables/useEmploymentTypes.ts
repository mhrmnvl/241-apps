import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { refDebounced } from '@vueuse/core'
import {
  queryInt,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { clampPageLimit } from '@/shared/table'
import { employmentTypeApi } from '../api/employmentTypeApi'
import type {
  CreateEmploymentTypeInput,
  UpdateEmploymentTypeInput,
} from '../types'

export const employmentTypeKeys = {
  all: ['employment-types'] as const,
  list: (params: { page: number; limit: number; search: string }) =>
    ['employment-types', 'list', params] as const,
  dropdown: ['employment-types', 'all'] as const,
}

export function useAllEmploymentTypes() {
  return useQuery({
    queryKey: employmentTypeKeys.dropdown,
    queryFn: () => employmentTypeApi.listAll(),
    staleTime: 5 * 60_000,
  })
}

export function useEmploymentTypes() {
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
    queryKey: computed(() => employmentTypeKeys.list(queryParams.value)),
    queryFn: () =>
      employmentTypeApi.list({
        page: queryParams.value.page,
        limit: queryParams.value.limit,
        search: queryParams.value.search || undefined,
      }),
  })

  function invalidate() {
    void queryClient.invalidateQueries({ queryKey: employmentTypeKeys.all })
  }

  const createMutation = useMutation({
    mutationFn: (payload: CreateEmploymentTypeInput) =>
      employmentTypeApi.create(payload),
    onSuccess: invalidate,
  })

  const updateMutation = useMutation({
    mutationFn: (input: { id: string; data: UpdateEmploymentTypeInput }) =>
      employmentTypeApi.update(input.id, input.data),
    onSuccess: invalidate,
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => employmentTypeApi.remove(id),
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
