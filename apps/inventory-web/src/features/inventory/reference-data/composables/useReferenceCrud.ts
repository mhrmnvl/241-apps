import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, onScopeDispose, ref, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import {
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { toast } from 'vue-sonner'
import { METADATA_QUERY_KEY } from './useInventoryMetadata'
import { queryKeys } from '@/shared/queryKeys'

interface ReferenceCrudConfig<TItem, TCreate, TUpdate> {
  key: string
  noun: string
  Noun: string
  list: (search?: string) => Promise<TItem[]>
  create: (payload: TCreate) => Promise<TItem>
  update: (id: string, payload: TUpdate) => Promise<TItem>
  remove: (id: string) => Promise<void>
}

export function useReferenceCrud<TItem, TCreate, TUpdate>(
  config: ReferenceCrudConfig<TItem, TCreate, TUpdate>,
) {
  const queryClient = useQueryClient()
  const search = useQueryState('search', queryString(''))
  const debouncedSearch = ref(search.value)

  let timer: ReturnType<typeof setTimeout> | undefined
  watch(search, (value) => {
    if (timer) clearTimeout(timer)
    timer = setTimeout(() => {
      debouncedSearch.value = value
    }, 300)
  })
  onScopeDispose(() => {
    if (timer) clearTimeout(timer)
  })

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
      toast.success(`${config.Noun} baru berhasil ditambahkan.`)
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, `Gagal menambahkan data ${config.noun}.`),
      )
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: TUpdate }) =>
      config.update(id, data),
    onSuccess: async () => {
      toast.success(`Data ${config.noun} berhasil diperbarui.`)
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, `Gagal memperbarui data ${config.noun}.`),
      )
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => config.remove(id),
    onSuccess: async () => {
      toast.success(`Data ${config.noun} berhasil dihapus.`)
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, `Gagal menghapus data ${config.noun}.`),
      )
    },
  })

  const items = computed(() => listQuery.data.value ?? [])
  const isSaving = computed(
    () => createMutation.isPending.value || updateMutation.isPending.value,
  )
  const loadError = computed(() =>
    listQuery.isError.value
      ? readServiceError(
          listQuery.error.value,
          `Gagal memuat data ${config.noun}.`,
        )
      : null,
  )

  return {
    search,
    items,
    isPending: listQuery.isPending,
    isError: listQuery.isError,
    loadError,
    isSaving,
    refetch: listQuery.refetch,
    createMutation,
    updateMutation,
    deleteMutation,
  }
}
