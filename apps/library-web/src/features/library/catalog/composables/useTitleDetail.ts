import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { catalogService } from '../services/catalogService'
import type {
  CreateCopyInput,
  UpdateCopyInput,
  UpdateTitleInput,
} from '../types'
import { queryKeys } from '@/shared/queryKeys'

export function useTitleDetail(titleId: Ref<string>) {
  const queryClient = useQueryClient()

  const titleQuery = useQuery({
    queryKey: queryKeys.titleById(titleId),
    queryFn: () => catalogService.getTitle(titleId.value),
    enabled: computed(() => Boolean(titleId.value)),
  })

  const copiesQuery = useQuery({
    queryKey: queryKeys.titleCopiesById(titleId),
    queryFn: () => catalogService.listCopies(titleId.value),
    enabled: computed(() => Boolean(titleId.value)),
  })

  const categoriesQuery = useQuery({
    queryKey: queryKeys.categories,
    queryFn: () => catalogService.listCategories(),
  })

  async function invalidateAll() {
    await Promise.all([
      queryClient.invalidateQueries({
        queryKey: queryKeys.titleById(titleId.value),
      }),
      queryClient.invalidateQueries({
        queryKey: queryKeys.titleCopiesById(titleId.value),
      }),
      queryClient.invalidateQueries({ queryKey: queryKeys.titles }),
      queryClient.invalidateQueries({ queryKey: queryKeys.dashboard }),
    ])
  }

  const updateTitleMutation = useMutation({
    mutationFn: (data: UpdateTitleInput) =>
      catalogService.updateTitle(titleId.value, data),
    onSuccess: async (updated) => {
      toast.success(`Judul "${updated.title}" berhasil diperbarui.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memperbarui judul buku.'))
    },
  })

  const createCopyMutation = useMutation({
    mutationFn: (payload: CreateCopyInput) =>
      catalogService.createCopy(titleId.value, payload),
    onSuccess: async (created) => {
      toast.success(`Eksemplar "${created.copyCode}" berhasil ditambahkan.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menambahkan eksemplar.'))
    },
  })

  const updateCopyMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateCopyInput }) =>
      catalogService.updateCopy(id, data),
    onSuccess: async (updated) => {
      toast.success(`Eksemplar "${updated.copyCode}" berhasil diperbarui.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memperbarui eksemplar.'))
    },
  })

  const deleteCopyMutation = useMutation({
    mutationFn: (id: string) => catalogService.deleteCopy(id),
    onSuccess: async () => {
      toast.success('Eksemplar berhasil dihapus.')
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menghapus eksemplar.'))
    },
  })

  return {
    title: computed(() => titleQuery.data.value ?? null),
    titlePending: titleQuery.isPending,
    titleError: titleQuery.isError,
    refetchTitle: titleQuery.refetch,
    copies: computed(() => copiesQuery.data.value ?? []),
    copiesPending: copiesQuery.isPending,
    copiesFailed: copiesQuery.isLoadingError,
    refetchCopies: copiesQuery.refetch,
    categories: computed(() => categoriesQuery.data.value ?? []),
    updateTitleMutation,
    createCopyMutation,
    updateCopyMutation,
    deleteCopyMutation,
  }
}
