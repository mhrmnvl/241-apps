import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import {
  queryBoolean,
  queryInt,
  queryPageSize,
  querySort,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { toast } from 'vue-sonner'
import { catalogService } from '../services/catalogService'
import type {
  CreateTitleInput,
  ListTitlesQuery,
  TitleSortBy,
  UpdateTitleInput,
} from '../types'
import { queryKeys } from '@/shared/queryKeys'

const SORT_COLUMN_MAP: Record<string, TitleSortBy> = {
  title: 'TITLE',
  author: 'AUTHOR',
  publishYear: 'PUBLISH_YEAR',
  createdAt: 'CREATED_AT',
}

export function useTitles() {
  const queryClient = useQueryClient()
  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())
  const search = useQueryState('search', queryString(''))
  const categoryId = useQueryState('category', queryString('ALL'))
  const availableOnly = useQueryState('available', queryBoolean(false))
  const sort = useQueryState('sort', querySort({ id: 'title', desc: false }))

  watch([search, categoryId, availableOnly, pageSize], () => {
    page.value = 1
  })

  const queryParams = computed<ListTitlesQuery>(() => ({
    page: page.value,
    limit: pageSize.value,
    search: search.value.trim() || undefined,
    categoryId: categoryId.value === 'ALL' ? undefined : categoryId.value,
    availableOnly: availableOnly.value ? true : undefined,
    sortBy: sort.value ? SORT_COLUMN_MAP[sort.value.id] : undefined,
    sortOrder: sort.value ? (sort.value.desc ? 'desc' : 'asc') : undefined,
  }))

  const titlesQuery = useQuery({
    queryKey: queryKeys.titlesList(queryParams),
    queryFn: () => catalogService.listTitles(queryParams.value),
  })

  const categoriesQuery = useQuery({
    queryKey: queryKeys.categories,
    queryFn: () => catalogService.listCategories(),
  })

  async function invalidate() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: queryKeys.titles }),
      queryClient.invalidateQueries({ queryKey: queryKeys.dashboard }),
    ])
  }

  const createMutation = useMutation({
    mutationFn: (payload: CreateTitleInput) =>
      catalogService.createTitle(payload),
    onSuccess: async (created) => {
      toast.success(`Judul "${created.title}" berhasil ditambahkan.`)
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menambahkan judul buku.'))
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateTitleInput }) =>
      catalogService.updateTitle(id, data),
    onSuccess: async (updated) => {
      toast.success(`Judul "${updated.title}" berhasil diperbarui.`)
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memperbarui judul buku.'))
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => catalogService.deleteTitle(id),
    onSuccess: async () => {
      toast.success('Judul buku berhasil dihapus.')
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menghapus judul buku.'))
    },
  })

  return {
    page,
    pageSize,
    search,
    categoryId,
    availableOnly,
    sort,
    titles: computed(() => titlesQuery.data.value?.data ?? []),
    totalItems: computed(() => titlesQuery.data.value?.meta.total ?? 0),
    isPending: titlesQuery.isPending,
    isError: titlesQuery.isError,
    refetch: titlesQuery.refetch,
    categories: computed(() => categoriesQuery.data.value ?? []),
    createMutation,
    updateMutation,
    deleteMutation,
  }
}
