import { computed, ref } from 'vue'
import type { Router } from 'vue-router'
import { toast } from 'vue-sonner'
import { extractCorrespondenceError } from '@/shared/api/errorMessage'
import { extractFirstFile } from '@/shared/api/imageUpload'
import { validateArchiveUpload } from '../schemas/incomingSchemas'
import type {
  CreateDispositionPayload,
  IncomingLetterDisposition,
  UpdateDispositionPayload,
  UpdateIncomingLetterPayload,
} from '../types'
import type { useIncomingLetterDetail } from './useIncomingLetterDetail'

type DetailStore = ReturnType<typeof useIncomingLetterDetail>

export function useIncomingDetailDialogs(detail: DetailStore, router: Router) {
  const editDialogOpen = ref(false)
  const editError = ref<string | null>(null)
  const deleteConfirmOpen = ref(false)

  const dispositionFormOpen = ref(false)
  const editingDisposition = ref<IncomingLetterDisposition | null>(null)
  const dispositionFormError = ref<string | null>(null)

  const statusDialogOpen = ref(false)
  const statusTarget = ref<IncomingLetterDisposition | null>(null)
  const statusError = ref<string | null>(null)
  const deletingDispositionId = ref<string | null>(null)

  const isEditSubmitting = computed(
    () =>
      detail.updateLetterMutation.isPending.value ||
      detail.uploadFileMutation.isPending.value,
  )
  const isDispositionSubmitting = computed(
    () =>
      detail.createDispositionMutation.isPending.value ||
      detail.updateDispositionMutation.isPending.value,
  )

  function openEditDialog(): void {
    editError.value = null
    editDialogOpen.value = true
  }

  async function handleUpdateLetter(payload: {
    id: string
    data: UpdateIncomingLetterPayload
    file: File | null
  }): Promise<void> {
    editError.value = null
    try {
      const result = await detail.updateLetterMutation.mutateAsync({
        id: payload.id,
        payload: payload.data,
        file: detail.canUpdateIncoming.value ? payload.file : null,
      })
      if (result.uploadError) {
        const message = extractCorrespondenceError(
          result.uploadError,
          'Data surat masuk tersimpan, tetapi unggah berkas scan gagal.',
        )
        editError.value = message
        toast.error(message)
        return
      }
      editDialogOpen.value = false
      toast.success(
        payload.file && detail.canUpdateIncoming.value
          ? 'Surat masuk dan berkas scan berhasil disimpan.'
          : 'Surat masuk berhasil diperbarui.',
      )
    } catch (error: unknown) {
      editError.value = extractCorrespondenceError(
        error,
        'Gagal memperbarui surat masuk.',
      )
    }
  }

  function confirmDeleteLetter(): void {
    const current = detail.letter.value
    if (!current) return
    detail.deleteLetterMutation.mutate(current.id, {
      onSuccess: () => {
        deleteConfirmOpen.value = false
        void router.push('/incoming')
      },
    })
  }

  function handleScanUpload(event: Event): void {
    const current = detail.letter.value
    if (!current || !detail.canUpdateIncoming.value) return
    const file = extractFirstFile(event)
    if (!file) return
    const validationError = validateArchiveUpload(file)
    if (validationError) {
      toast.error(validationError)
      return
    }
    detail.uploadFileMutation.mutate({ id: current.id, file })
  }

  function openAddDisposition(): void {
    editingDisposition.value = null
    dispositionFormError.value = null
    dispositionFormOpen.value = true
  }

  function openEditDisposition(item: IncomingLetterDisposition): void {
    editingDisposition.value = item
    dispositionFormError.value = null
    dispositionFormOpen.value = true
  }

  function openStatusDialog(item: IncomingLetterDisposition): void {
    statusTarget.value = item
    statusError.value = null
    statusDialogOpen.value = true
  }

  function handleCreateDisposition(payload: CreateDispositionPayload): void {
    const current = detail.letter.value
    if (!current) return
    dispositionFormError.value = null
    detail.createDispositionMutation.mutate(
      { incomingLetterId: current.id, payload },
      {
        onSuccess: () => {
          dispositionFormOpen.value = false
        },
        onError: (error: unknown) => {
          dispositionFormError.value = extractCorrespondenceError(
            error,
            'Gagal menambahkan disposisi.',
          )
        },
      },
    )
  }

  function handleUpdateDisposition(payload: {
    id: string
    data: UpdateDispositionPayload
  }): void {
    dispositionFormError.value = null
    detail.updateDispositionMutation.mutate(
      { id: payload.id, payload: payload.data },
      {
        onSuccess: () => {
          dispositionFormOpen.value = false
        },
        onError: (error: unknown) => {
          dispositionFormError.value = extractCorrespondenceError(
            error,
            'Gagal memperbarui disposisi.',
          )
        },
      },
    )
  }

  function handleUpdateStatus(payload: {
    id: string
    data: UpdateDispositionPayload
  }): void {
    statusError.value = null
    detail.updateDispositionMutation.mutate(
      { id: payload.id, payload: payload.data },
      {
        onSuccess: () => {
          statusDialogOpen.value = false
        },
        onError: (error: unknown) => {
          statusError.value = extractCorrespondenceError(
            error,
            'Gagal memperbarui status disposisi.',
          )
        },
      },
    )
  }

  function handleDeleteDisposition(item: IncomingLetterDisposition): void {
    deletingDispositionId.value = item.id
    detail.deleteDispositionMutation.mutate(item.id, {
      onSettled: () => {
        deletingDispositionId.value = null
      },
    })
  }

  return {
    editDialogOpen,
    editError,
    deleteConfirmOpen,
    dispositionFormOpen,
    editingDisposition,
    dispositionFormError,
    statusDialogOpen,
    statusTarget,
    statusError,
    deletingDispositionId,
    isEditSubmitting,
    isDispositionSubmitting,
    openEditDialog,
    handleUpdateLetter,
    confirmDeleteLetter,
    handleScanUpload,
    openAddDisposition,
    openEditDisposition,
    openStatusDialog,
    handleCreateDisposition,
    handleUpdateDisposition,
    handleUpdateStatus,
    handleDeleteDisposition,
  }
}
