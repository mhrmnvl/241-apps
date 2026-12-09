import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { extractCorrespondenceError } from '@/shared/api/errorMessage'
import type {
  CreateIncomingLetterPayload,
  IncomingLetter,
  SaveIncomingLetterResult,
  UpdateIncomingLetterPayload,
} from '../types'
import type { useIncomingLetters } from './useIncomingLetters'

type IncomingListStore = ReturnType<typeof useIncomingLetters>

export function useIncomingListDialogs(list: IncomingListStore) {
  const filterOpen = ref(false)
  const formDialogOpen = ref(false)
  const editingLetter = ref<IncomingLetter | null>(null)
  const formError = ref<string | null>(null)

  const isSubmitting = computed(
    () =>
      list.createMutation.isPending.value ||
      list.updateMutation.isPending.value,
  )

  function openFormDialog(letter: IncomingLetter | null): void {
    editingLetter.value = letter
    formError.value = null
    formDialogOpen.value = true
  }

  async function runFormSave(
    save: (file: File | null) => Promise<SaveIncomingLetterResult>,
    file: File | null,
    messages: { uploadFail: string; success: string; fail: string },
  ): Promise<void> {
    formError.value = null
    const uploadFile = list.canUpdate.value ? file : null
    try {
      const result = await save(uploadFile)
      if (result.uploadError) {
        const message = extractCorrespondenceError(
          result.uploadError,
          messages.uploadFail,
        )
        editingLetter.value = result.letter
        formError.value = message
        toast.error(message)
        return
      }
      formDialogOpen.value = false
      toast.success(
        uploadFile
          ? 'Surat masuk dan berkas scan berhasil disimpan.'
          : messages.success,
      )
    } catch (error: unknown) {
      formError.value = extractCorrespondenceError(error, messages.fail)
    }
  }

  function handleCreateSubmit(payload: {
    data: CreateIncomingLetterPayload
    file: File | null
  }): void {
    void runFormSave(
      (file) =>
        list.createMutation.mutateAsync({ payload: payload.data, file }),
      payload.file,
      {
        uploadFail:
          'Surat masuk sudah tercatat, tetapi unggah berkas scan gagal. Klik Simpan untuk mengunggah ulang.',
        success: 'Surat masuk berhasil dicatat.',
        fail: 'Gagal mencatat surat masuk.',
      },
    )
  }

  function handleUpdateSubmit(payload: {
    id: string
    data: UpdateIncomingLetterPayload
    file: File | null
  }): void {
    void runFormSave(
      (file) =>
        list.updateMutation.mutateAsync({
          id: payload.id,
          payload: payload.data,
          file,
        }),
      payload.file,
      {
        uploadFail:
          'Data surat masuk tersimpan, tetapi unggah berkas scan gagal. Silakan coba lagi.',
        success: 'Surat masuk berhasil diperbarui.',
        fail: 'Gagal memperbarui surat masuk.',
      },
    )
  }

  return {
    filterOpen,
    formDialogOpen,
    editingLetter,
    formError,
    isSubmitting,
    openFormDialog,
    handleCreateSubmit,
    handleUpdateSubmit,
  }
}
