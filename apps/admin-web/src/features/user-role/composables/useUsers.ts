import { computed, ref, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { watchDebounced } from '@vueuse/core'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  queryInt,
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { userRoleApi } from '../api/userRoleApi'
import type { ListUsersQuery } from '../types'
import { queryKeys } from '@/shared/queryKeys'

export function useUsers() {
  const { can } = useRoleGuard()
  const queryClient = useQueryClient()

  const page = useQueryState('page', queryInt(1))
  const limit = useQueryState('limit', queryPageSize())
  const roleCode = useQueryState('roleCode', queryString(''))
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

  const canReadRoles = computed(() => can('roles.read'))

  const queryParams = computed<ListUsersQuery>(() => ({
    page: page.value,
    limit: limit.value,
    roleCode: roleCode.value || undefined,
    search: search.value || undefined,
  }))

  const usersQuery = useQuery({
    queryKey: queryKeys.usersList(queryParams),
    queryFn: () => userRoleApi.listUsers(queryParams.value),
  })

  const rolesQuery = useQuery({
    queryKey: queryKeys.roles,
    queryFn: userRoleApi.listRoles,
    enabled: canReadRoles,
  })

  const assignMutation = useMutation({
    mutationFn: ({ roleId, userId }: { roleId: string; userId: string }) =>
      userRoleApi.assignRole(roleId, userId),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.users })
    },
  })

  const unassignMutation = useMutation({
    mutationFn: ({ roleId, userId }: { roleId: string; userId: string }) =>
      userRoleApi.unassignRole(roleId, userId),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.users })
    },
  })

  function setRoleFilter(value: string) {
    roleCode.value = value === 'ALL' ? '' : value
    page.value = 1
  }

  function setPage(nextPage: number) {
    page.value = nextPage
  }

  function setPageSize(nextLimit: number) {
    limit.value = nextLimit
    page.value = 1
  }

  return {
    page,
    limit,
    roleCode,
    searchInput,
    canReadRoles,
    usersQuery,
    rolesQuery,
    assignMutation,
    unassignMutation,
    setRoleFilter,
    setPage,
    setPageSize,
  }
}
