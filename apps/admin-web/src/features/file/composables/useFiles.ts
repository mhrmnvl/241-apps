import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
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
    isError: computed(() => query.isError.value),
    isUploading: computed(() => uploadMutation.isPending.value),
    isDeleting: computed(() => deleteMutation.isPending.value),
    refetch: () => query.refetch(),
    uploadFile: (file: File) => uploadMutation.mutateAsync(file),
    deleteFile: (id: string) => deleteMutation.mutateAsync(id),
  }
}
