import { ref } from 'vue'
import { useMutation } from '@tanstack/vue-query'
import { rdmApi } from '../api/rdmApi'
import type { RdmImportPreviewDto, RdmImportResponseDto } from '../types'
import { rdmErrorMessage } from '../utils/rdmDownload'

export function useRdmImport(teachingAssignmentId: () => string) {
  const selectedFile = ref<File | null>(null)
  const preview = ref<RdmImportPreviewDto | null>(null)
  const importResult = ref<RdmImportResponseDto | null>(null)
  const error = ref<string | null>(null)

  const previewMutation = useMutation({
    mutationFn: (file: File) =>
      rdmApi.previewImport({
        teachingAssignmentId: teachingAssignmentId(),
        file,
      }),
    onSuccess: (data) => {
      preview.value = data
    },
    onError: (err) => {
      error.value = rdmErrorMessage(err, 'Gagal mempratinjau file impor RDM.')
    },
  })

  const confirmMutation = useMutation({
    mutationFn: (file: File) =>
      rdmApi.confirmImport({
        teachingAssignmentId: teachingAssignmentId(),
        file,
      }),
    onSuccess: (data) => {
      importResult.value = data
    },
    onError: (err) => {
      error.value = rdmErrorMessage(err, 'Gagal mengimpor nilai RDM.')
    },
  })

  async function setFile(file: File | null): Promise<void> {
    selectedFile.value = file
    preview.value = null
    importResult.value = null
    error.value = null
    if (!file || !teachingAssignmentId()) return
    try {
      await previewMutation.mutateAsync(file)
    } catch {
      return
    }
  }

  async function confirm(): Promise<RdmImportResponseDto | null> {
    if (!selectedFile.value || !preview.value || !teachingAssignmentId()) {
      return null
    }
    error.value = null
    try {
      return await confirmMutation.mutateAsync(selectedFile.value)
    } catch {
      return null
    }
  }

  function reset(): void {
    selectedFile.value = null
    preview.value = null
    importResult.value = null
    error.value = null
  }

  return {
    selectedFile,
    preview,
    importResult,
    isPreviewing: previewMutation.isPending,
    isImporting: confirmMutation.isPending,
    error,
    setFile,
    confirm,
    reset,
  }
}
