import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { refDebounced } from '@vueuse/core'
import {
  queryEnum,
  queryInt,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { clampPageLimit } from '@/shared/table'
import { employeeApi } from '../api/employeeApi'
import type { EmployeeStatusFilter } from '../types'

const STATUS_VALUES: readonly EmployeeStatusFilter[] = [
  'all',
  'active',
  'inactive',
]

export const employeeKeys = {
  all: ['employees'] as const,
  list: (params: Record<string, unknown>) =>
    ['employees', 'list', params] as const,
  accounts: (params: Record<string, unknown>) =>
    ['employees', 'accounts', params] as const,
}

export function useEmployees() {
  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryInt(10))
  const keyword = useQueryState('search', queryString(''))
  const positionCategoryId = useQueryState(
    'positionCategoryId',
    queryString(''),
  )
  const statusFilter = useQueryState('status', queryEnum(STATUS_VALUES, 'all'))
  const debouncedKeyword = refDebounced(keyword, 350)

  const queryParams = computed(() => ({
    page: page.value,
    limit: clampPageLimit(pageSize.value),
    search: debouncedKeyword.value.trim() || undefined,
    positionCategoryId: positionCategoryId.value || undefined,
    isActive:
      statusFilter.value === 'all'
        ? undefined
        : statusFilter.value === 'active',
  }))

  const listQuery = useQuery({
    queryKey: computed(() => employeeKeys.list(queryParams.value)),
    queryFn: () => employeeApi.list(queryParams.value),
  })

  function resetFilters() {
    positionCategoryId.value = ''
    statusFilter.value = 'all'
    page.value = 1
  }

  return {
    page,
    pageSize,
    keyword,
    positionCategoryId,
    statusFilter,
    queryParams,
    listQuery,
    resetFilters,
  }
}
