import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { refDebounced } from '@vueuse/core'
import {
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { toast } from 'vue-sonner'
import { METADATA_QUERY_KEY } from './useInventoryMetadata'
import { queryKeys } from '@/shared/queryKeys'

export interface ReferenceResource<TItem, TCreate, TUpdate> {
  key: string
  list: (search?: string) => Promise<TItem[]>
  create: (payload: TCreate) => Promise<TItem>
  update: (id: string, payload: TUpdate) => Promise<TItem>
  remove: (id: string) => Promise<void>
}

export function useReferenceCrud<TItem, TCreate, TUpdate>(
  config: ReferenceResource<TItem, TCreate, TUpdate>,
  label: string,
) {
  const noun = label.toLowerCase()
  const queryClient = useQueryClient()
  const search = useQueryState('search', queryString(''))
  const debouncedSearch = refDebounced(search, 350)

  const queryKey = computed(() => [
    'inventory',
    'reference-data',
    config.key,
    debouncedSearch.value.trim(),
  ])

  const listQuery = useQuery({
    queryKey,
    queryFn: () => config.list(debouncedSearch.value),
  })

  async function invalidate() {
    await Promise.all([
      queryClient.invalidateQueries({
        queryKey: queryKeys.referenceData(config.key),
      }),
      queryClient.invalidateQueries({ queryKey: METADATA_QUERY_KEY }),
    ])
  }

  const createMutation = useMutation({
    mutationFn: (payload: TCreate) => config.create(payload),
    onSuccess: async () => {
      toast.success(`${label} baru berhasil ditambahkan.`)
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, `Gagal menambahkan data ${noun}.`))
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: TUpdate }) =>
      config.update(id, data),
    onSuccess: async () => {
      toast.success(`Data ${noun} berhasil diperbarui.`)
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, `Gagal memperbarui data ${noun}.`))
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => config.remove(id),
    onSuccess: async () => {
      toast.success(`Data ${noun} berhasil dihapus.`)
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, `Gagal menghapus data ${noun}.`))
    },
  })

  const items = computed(() => listQuery.data.value ?? [])
  const isSaving = computed(
    () => createMutation.isPending.value || updateMutation.isPending.value,
  )
  const loadError = computed(() =>
    listQuery.isError.value
      ? readServiceError(listQuery.error.value, `Gagal memuat data ${noun}.`)
      : null,
  )

  return {
    search,
    items,
    isPending: listQuery.isPending,
    isFetching: listQuery.isFetching,
    loadError,
    isSaving,
    refetch: listQuery.refetch,
    createMutation,
    updateMutation,
    deleteMutation,
  }
}
