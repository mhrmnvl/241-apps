import { computed, type ComputedRef, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { extractCorrespondenceError } from '@/shared/api/errorMessage'
import { useAuthenticatedAsset } from '@mts241alikhlash/web-shared/composables/useAuthenticatedAsset'
import { incomingService } from '../services/incomingService'
import type {
  CreateDispositionPayload,
  UpdateDispositionPayload,
  UpdateIncomingLetterPayload,
} from '../types'
import {
  downloadIncomingFileWithToast,
  saveIncomingWithOptionalScan,
} from './incomingFileActions'

export function useIncomingLetterDetail(letterId: ComputedRef<string>) {
  const { hasPermission } = useAuthSession()
  const queryClient = useQueryClient()

  const canUpdateIncoming = computed(() =>
    hasPermission('correspondence-incoming.update'),
  )
  const canDeleteIncoming = computed(() =>
    hasPermission('correspondence-incoming.delete'),
  )
  const canManageDispositions = computed(() =>
    hasPermission('correspondence-dispositions.manage'),
  )

  const letterQuery = useQuery({
    queryKey: computed(() => [
      'correspondence',
      'incoming-letter',
      letterId.value,
    ]),
    queryFn: () => incomingService.getById(letterId.value),
    enabled: computed(() => Boolean(letterId.value)),
  })

  const scanAsset = useAuthenticatedAsset(
    () => {
      const letter = letterQuery.data.value
      if (!letter?.fileStorageKey) {
        return Promise.resolve(null)
      }
      return incomingService.downloadFile(letter.id)
    },
    { immediate: false },
  )

  watch(
    () => {
      const letter = letterQuery.data.value
      return letter
        ? `${letter.id}:${letter.fileStorageKey ?? ''}:${letter.updatedAt}`
        : ''
    },
    () => {
      const letter = letterQuery.data.value
      if (letter?.fileStorageKey) {
        void scanAsset.reload()
      } else {
        scanAsset.clear()
      }
    },
    { immediate: true },
  )

  function invalidateDetail(): void {
    void queryClient.invalidateQueries({
      queryKey: ['correspondence', 'incoming-letter', letterId.value],
    })
    void queryClient.invalidateQueries({
      queryKey: ['correspondence', 'incoming-letters'],
    })
    void queryClient.invalidateQueries({
      queryKey: ['correspondence', 'dashboard'],
    })
  }

  const updateLetterMutation = useMutation({
    mutationFn: (input: {
      id: string
      payload: UpdateIncomingLetterPayload
      file: File | null
    }) =>
      saveIncomingWithOptionalScan(
        () => incomingService.update(input.id, input.payload),
        input.file,
        'Data surat masuk tersimpan, tetapi unggah berkas scan gagal.',
      ),
    onSuccess: (result) => {
      queryClient.setQueryData(
        ['correspondence', 'incoming-letter', result.letter.id],
        result.letter,
      )
      invalidateDetail()
    },
  })

  const uploadFileMutation = useMutation({
    mutationFn: (input: { id: string; file: File }) =>
      incomingService.uploadFile(input.id, input.file),
    onSuccess: (updated) => {
      queryClient.setQueryData(
        ['correspondence', 'incoming-letter', updated.id],
        updated,
      )
      invalidateDetail()
      toast.success('Berkas scan surat masuk berhasil diunggah.')
    },
    onError: (error: unknown) => {
      toast.error(
        extractCorrespondenceError(error, 'Gagal mengunggah berkas scan.'),
      )
    },
  })

  const deleteLetterMutation = useMutation({
    mutationFn: (id: string) => incomingService.remove(id),
    onSuccess: () => {
      invalidateDetail()
      toast.success('Surat masuk berhasil dihapus.')
    },
    onError: (error: unknown) => {
      toast.error(
        extractCorrespondenceError(error, 'Gagal menghapus surat masuk.'),
      )
    },
  })

  const createDispositionMutation = useMutation({
    mutationFn: (input: {
      incomingLetterId: string
      payload: CreateDispositionPayload
    }) =>
      incomingService.createDisposition(input.incomingLetterId, input.payload),
    onSuccess: () => {
      invalidateDetail()
      toast.success('Disposisi berhasil ditambahkan.')
    },
  })

  const updateDispositionMutation = useMutation({
    mutationFn: (input: { id: string; payload: UpdateDispositionPayload }) =>
      incomingService.updateDisposition(input.id, input.payload),
    onSuccess: () => {
      invalidateDetail()
      toast.success('Disposisi berhasil diperbarui.')
    },
  })

  const deleteDispositionMutation = useMutation({
    mutationFn: (id: string) => incomingService.removeDisposition(id),
    onSuccess: () => {
      invalidateDetail()
      toast.success('Disposisi berhasil dihapus.')
    },
    onError: (error: unknown) => {
      toast.error(
        extractCorrespondenceError(error, 'Gagal menghapus disposisi.'),
      )
    },
  })

  return {
    canUpdateIncoming,
    canDeleteIncoming,
    canManageDispositions,
    letter: letterQuery.data,
    isPending: letterQuery.isPending,
    isError: letterQuery.isError,
    refetch: letterQuery.refetch,
    scanUrl: scanAsset.objectUrl,
    scanLoading: scanAsset.loading,
    scanError: scanAsset.error,
    reloadScan: scanAsset.reload,
    updateLetterMutation,
    uploadFileMutation,
    deleteLetterMutation,
    createDispositionMutation,
    updateDispositionMutation,
    deleteDispositionMutation,
    downloadFile: downloadIncomingFileWithToast,
  }
}
