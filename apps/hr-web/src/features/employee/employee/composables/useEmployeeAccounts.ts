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
import type { Employee, EmployeeStatusFilter } from '../types'
import { employeeKeys } from './useEmployees'

const STATUS_VALUES: readonly EmployeeStatusFilter[] = [
  'all',
  'active',
  'inactive',
]

export function useEmployeeAccounts() {
  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryInt(10))
  const keyword = useQueryState('search', queryString(''))
  const categoryFilter = useQueryState('categoryId', queryString('all'))
  const positionFilter = useQueryState('positionId', queryString('all'))
  const statusFilter = useQueryState('status', queryEnum(STATUS_VALUES, 'all'))
  const debouncedKeyword = refDebounced(keyword, 350)

  const queryParams = computed(() => ({
    page: page.value,
    limit: clampPageLimit(pageSize.value),
    search: debouncedKeyword.value.trim() || undefined,
    positionCategoryId:
      categoryFilter.value !== 'all' ? categoryFilter.value : undefined,
    positionId: positionFilter.value,
    isActive:
      statusFilter.value === 'all'
        ? undefined
        : statusFilter.value === 'active',
  }))

  const listQuery = useQuery({
    queryKey: computed(() => employeeKeys.accounts(queryParams.value)),
    queryFn: async (): Promise<{ data: Employee[]; total: number }> => {
      const base = {
        search: queryParams.value.search,
        positionCategoryId: queryParams.value.positionCategoryId,
        isActive: queryParams.value.isActive,
      }
      if (queryParams.value.positionId !== 'all') {
        const allRows = await employeeApi.listAll(base)
        const matched = allRows.filter((emp) =>
          emp.positions?.some(
            (ep) => ep.position?.id === queryParams.value.positionId,
          ),
        )
        const start = (queryParams.value.page - 1) * queryParams.value.limit
        return {
          data: matched.slice(start, start + queryParams.value.limit),
          total: matched.length,
        }
      }
      const res = await employeeApi.list({
        ...base,
        page: queryParams.value.page,
        limit: queryParams.value.limit,
      })
      return { data: res.data, total: res.meta.total }
    },
  })

  function resetFilters() {
    categoryFilter.value = 'all'
    positionFilter.value = 'all'
    statusFilter.value = 'all'
    page.value = 1
  }

  return {
    page,
    pageSize,
    keyword,
    categoryFilter,
    positionFilter,
    statusFilter,
    listQuery,
    resetFilters,
  }
}
