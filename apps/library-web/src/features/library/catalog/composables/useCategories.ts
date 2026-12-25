import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { catalogService } from '../services/catalogService'
import type { CreateCategoryInput, UpdateCategoryInput } from '../types'
import { queryKeys } from '@/shared/queryKeys'

export function useCategories() {
  const queryClient = useQueryClient()

  const query = useQuery({
    queryKey: queryKeys.categories,
    queryFn: () => catalogService.listCategories(),
  })

  async function invalidate() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: queryKeys.categories }),
      queryClient.invalidateQueries({ queryKey: queryKeys.titles }),
    ])
  }

  const createMutation = useMutation({
    mutationFn: (payload: CreateCategoryInput) =>
      catalogService.createCategory(payload),
    onSuccess: async (created) => {
      toast.success(`Kategori "${created.name}" berhasil ditambahkan.`)
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menambahkan kategori.'))
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateCategoryInput }) =>
      catalogService.updateCategory(id, data),
    onSuccess: async (updated) => {
      toast.success(`Kategori "${updated.name}" berhasil diperbarui.`)
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memperbarui kategori.'))
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => catalogService.deleteCategory(id),
    onSuccess: async () => {
      toast.success('Kategori berhasil dihapus.')
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menghapus kategori.'))
    },
  })

  return {
    categories: computed(() => query.data.value ?? []),
    isPending: query.isPending,
    isError: query.isError,
    refetch: query.refetch,
    createMutation,
    updateMutation,
    deleteMutation,
  }
}
