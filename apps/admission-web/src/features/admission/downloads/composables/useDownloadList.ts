import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { admissionKeys } from '../../shared/queryKeys'
import {
  createDownload,
  deleteDownload,
  listDownloads,
  reorderDownloads,
  updateDownload,
} from '../api/downloadApi'
import type { DownloadSavePayload } from '../types'

export function useDownloadList() {
  const queryClient = useQueryClient()

  const downloadsQuery = useQuery({
    queryKey: admissionKeys.downloads.all,
    queryFn: listDownloads,
  })

  async function invalidate(): Promise<void> {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: admissionKeys.downloads.all }),
      queryClient.invalidateQueries({
        queryKey: admissionKeys.public.activeDownloads(),
      }),
    ])
  }

  const saveMutation = useMutation({
    mutationFn: async (input: {
      id: string | null
      payload: DownloadSavePayload
    }) =>
      input.id
        ? updateDownload(input.id, input.payload)
        : createDownload(input.payload),
    onSuccess: async (_data, input) => {
      await invalidate()
      toast.success(
        input.id
          ? 'Berkas unduhan berhasil diperbarui.'
          : 'Berkas unduhan berhasil ditambahkan.',
      )
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menyimpan berkas unduhan.'))
    },
  })

  const deleteMutation = useMutation({
    mutationFn: deleteDownload,
    onSuccess: async () => {
      await invalidate()
      toast.success('Berkas unduhan berhasil dihapus.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menghapus berkas unduhan.'))
    },
  })

  const reorderMutation = useMutation({
    mutationFn: reorderDownloads,
    onSuccess: async () => {
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal mengubah urutan berkas.'))
    },
  })

  return {
    downloadsQuery,
    saveDownload: (id: string | null, payload: DownloadSavePayload) =>
      saveMutation.mutateAsync({ id, payload }),
    isSaving: saveMutation.isPending,
    removeDownload: (id: string) => deleteMutation.mutateAsync(id),
    isDeleting: deleteMutation.isPending,
    reorderDownloads: (ids: string[]) => reorderMutation.mutateAsync(ids),
  }
}
