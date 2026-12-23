import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { admissionKeys } from '../../shared/queryKeys'
import {
  createDocumentType,
  deleteDocumentType,
  listDocumentTypes,
  reorderDocumentTypes,
  updateDocumentType,
} from '../api/documentTypeApi'
import type { DocumentTypeFormPayload } from '../types'

export function useDocumentTypeList() {
  const queryClient = useQueryClient()

  const typesQuery = useQuery({
    queryKey: admissionKeys.documentTypes.all,
    queryFn: listDocumentTypes,
  })

  function invalidate(): Promise<void> {
    return queryClient.invalidateQueries({
      queryKey: admissionKeys.documentTypes.all,
    })
  }

  const saveMutation = useMutation({
    mutationFn: async (input: {
      id: string | null
      payload: DocumentTypeFormPayload
    }) =>
      input.id
        ? updateDocumentType(input.id, input.payload)
        : createDocumentType(input.payload),
    onSuccess: async (_data, input) => {
      await invalidate()
      toast.success(
        input.id
          ? 'Jenis berkas berhasil diperbarui.'
          : 'Jenis berkas berhasil ditambahkan.',
      )
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menyimpan jenis berkas.'))
    },
  })

  const deleteMutation = useMutation({
    mutationFn: deleteDocumentType,
    onSuccess: async () => {
      await invalidate()
      toast.success('Jenis berkas berhasil dihapus.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menghapus jenis berkas.'))
    },
  })

  const reorderMutation = useMutation({
    mutationFn: reorderDocumentTypes,
    onSuccess: async () => {
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(
        readServiceError(err, 'Gagal mengubah urutan jenis berkas.'),
      )
    },
  })

  return {
    typesQuery,
    saveType: (id: string | null, payload: DocumentTypeFormPayload) =>
      saveMutation.mutateAsync({ id, payload }),
    isSaving: saveMutation.isPending,
    removeType: (id: string) => deleteMutation.mutateAsync(id),
    isDeleting: deleteMutation.isPending,
    reorderTypes: (ids: string[]) => reorderMutation.mutateAsync(ids),
  }
}
