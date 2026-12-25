import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { fileApi } from '../api/fileApi'

export const FILES_QUERY_KEY = ['admin', 'files'] as const

export function useFiles() {
  const queryClient = useQueryClient()

  const query = useQuery({
    queryKey: FILES_QUERY_KEY,
    queryFn: () => fileApi.list(),
  })

  const uploadMutation = useMutation({
    mutationFn: (file: File) => fileApi.upload(file),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: FILES_QUERY_KEY })
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => fileApi.remove(id),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: FILES_QUERY_KEY })
    },
  })

  return {
    files: computed(() => query.data.value ?? []),
    isLoading: computed(() => query.isPending.value),
    isFetching: computed(() => query.isFetching.value),
    errorMessage: computed(() =>
      query.isError.value
        ? readServiceError(
            query.error.value,
            'Terjadi kesalahan saat mengambil daftar berkas.',
          )
        : null,
    ),
    isUploading: computed(() => uploadMutation.isPending.value),
    refetch: () => query.refetch(),
    uploadFile: (file: File) => uploadMutation.mutateAsync(file),
    deleteFile: (id: string) => deleteMutation.mutateAsync(id),
  }
}
