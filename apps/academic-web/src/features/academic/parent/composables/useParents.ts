import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import {
  OCCUPATIONS,
  referenceListApi,
} from '@/features/academic/reference-list'
import { parentApi } from '../api/parentApi'
import type { CreateParentPayload, UpdateParentPayload } from '../types'
import { queryKeys } from '@/shared/queryKeys'

const PARENTS_KEY = ['academic', 'parents'] as const

export function useParents() {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()

  const canReadOccupations = computed(() => can('occupations.read'))

  const page = useQueryState<number>('page', {
    defaultValue: 1,
    parse: (v) => {
      const n = Number(v)
      return Number.isInteger(n) && n > 0 ? n : 1
    },
    serialize: (v) => String(v),
  })

  const pageSize = useQueryState('limit', queryPageSize())

  const search = useQueryState('search', queryString(''))
  const occupationId = useQueryState('occupationId', queryString(''))

  const listQuery = useQuery({
    queryKey: computed(() => [
      ...PARENTS_KEY,
      page.value,
      pageSize.value,
      search.value,
      occupationId.value,
    ]),
    queryFn: () =>
      parentApi.list({
        page: page.value,
        limit: pageSize.value,
        search: search.value.trim() || undefined,
        occupationId: occupationId.value || undefined,
      }),
  })

  const occupationsQuery = useQuery({
    queryKey: queryKeys.referenceList(OCCUPATIONS.path),
    queryFn: () => referenceListApi.list(OCCUPATIONS),
    enabled: canReadOccupations,
  })

  const createMutation = useMutation({
    mutationFn: (payload: CreateParentPayload) => parentApi.create(payload),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: PARENTS_KEY })
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({
      id,
      payload,
    }: {
      id: string
      payload: UpdateParentPayload
    }) => parentApi.update(id, payload),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: PARENTS_KEY })
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => parentApi.remove(id),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: PARENTS_KEY })
    },
  })

  return {
    items: computed(() => listQuery.data.value?.data ?? []),
    totalItems: computed(() => listQuery.data.value?.meta.total ?? 0),
    isLoading: computed(() => listQuery.isPending.value),
    isError: computed(() => listQuery.isError.value),
    isFetching: computed(() => listQuery.isFetching.value),
    refetch: listQuery.refetch,
    occupations: computed(() => occupationsQuery.data.value ?? []),
    canReadOccupations,
    page,
    pageSize,
    search,
    occupationId,
    isSaving: computed(
      () => createMutation.isPending.value || updateMutation.isPending.value,
    ),
    createParent: createMutation.mutateAsync,
    updateParent: updateMutation.mutateAsync,
    deleteParent: deleteMutation.mutateAsync,
  }
}
