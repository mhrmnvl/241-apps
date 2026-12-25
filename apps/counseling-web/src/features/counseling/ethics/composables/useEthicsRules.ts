import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import {
  queryEnum,
  queryInt,
  queryPageSize,
  querySort,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { toast } from 'vue-sonner'
import { ethicsService } from '../services/ethicsService'
import type {
  CreateEthicsRuleInput,
  EthicsSortBy,
  ListEthicsRulesQuery,
  UpdateEthicsRuleInput,
} from '../types'
import { queryKeys } from '@/shared/queryKeys'

const SORT_COLUMN_MAP: Record<string, EthicsSortBy> = {
  sortOrder: 'SORT_ORDER',
  code: 'CODE',
  severity: 'SEVERITY',
  points: 'POINTS',
  createdAt: 'CREATED_AT',
}

export function useEthicsRules() {
  const queryClient = useQueryClient()
  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())
  const search = useQueryState('search', queryString(''))
  const severity = useQueryState(
    'severity',
    queryEnum(['ALL', 'LIGHT', 'MODERATE', 'SEVERE'] as const, 'ALL'),
  )
  const activeFilter = useQueryState(
    'isActive',
    queryEnum(['ALL', 'ACTIVE', 'INACTIVE'] as const, 'ALL'),
  )
  const sort = useQueryState(
    'sort',
    querySort({ id: 'sortOrder', desc: false }),
  )

  watch([search, severity, activeFilter, pageSize], () => {
    page.value = 1
  })

  const queryParams = computed<ListEthicsRulesQuery>(() => ({
    page: page.value,
    limit: pageSize.value,
    search: search.value.trim() || undefined,
    severity: severity.value === 'ALL' ? undefined : severity.value,
    isActive:
      activeFilter.value === 'ALL'
        ? undefined
        : activeFilter.value === 'ACTIVE',
    sortBy: sort.value ? SORT_COLUMN_MAP[sort.value.id] : undefined,
    sortOrder: sort.value ? (sort.value.desc ? 'desc' : 'asc') : undefined,
  }))

  const listQuery = useQuery({
    queryKey: queryKeys.ethicsList(queryParams),
    queryFn: () => ethicsService.list(queryParams.value),
  })

  async function invalidate() {
    await queryClient.invalidateQueries({ queryKey: queryKeys.ethics })
  }

  const createMutation = useMutation({
    mutationFn: (payload: CreateEthicsRuleInput) =>
      ethicsService.create(payload),
    onSuccess: async (created) => {
      toast.success(`Aturan "${created.code}" berhasil ditambahkan.`)
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, 'Gagal menambahkan aturan kode etik.'),
      )
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateEthicsRuleInput }) =>
      ethicsService.update(id, data),
    onSuccess: async (updated) => {
      toast.success(`Aturan "${updated.code}" berhasil diperbarui.`)
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, 'Gagal memperbarui aturan kode etik.'),
      )
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => ethicsService.remove(id),
    onSuccess: async () => {
      toast.success('Aturan kode etik berhasil dihapus.')
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menghapus aturan kode etik.'))
    },
  })

  return {
    page,
    pageSize,
    search,
    severity,
    activeFilter,
    sort,
    rules: computed(() => listQuery.data.value?.data ?? []),
    totalItems: computed(() => listQuery.data.value?.meta.total ?? 0),
    isPending: listQuery.isPending,
    isError: listQuery.isError,
    refetch: listQuery.refetch,
    createMutation,
    updateMutation,
    deleteMutation,
  }
}
