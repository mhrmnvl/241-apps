import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref } from 'vue'
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { assessmentItemQueryKeys } from '../../assessment-item'
import { finalScoreKeys } from '../../final-score/queryKeys'
import { studentScoreQueryKeys } from '../../student-score'
import { rdmApi } from '../api/rdmApi'
import { rdmKeys } from '../queryKeys'
import type { RdmImportPreviewDto, RdmImportResponseDto } from '../types'

export function useRdmImport(teachingAssignmentId: () => string) {
  const queryClient = useQueryClient()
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
      error.value = readServiceError(err, 'Gagal mempratinjau file impor RDM.')
    },
  })

  const confirmMutation = useMutation({
    mutationFn: (file: File) =>
      rdmApi.confirmImport({
        teachingAssignmentId: teachingAssignmentId(),
        file,
      }),
    onSuccess: async (data) => {
      importResult.value = data
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: rdmKeys.all }),
        queryClient.invalidateQueries({
          queryKey: assessmentItemQueryKeys.all,
        }),
        queryClient.invalidateQueries({ queryKey: studentScoreQueryKeys.all }),
        queryClient.invalidateQueries({ queryKey: finalScoreKeys.all }),
      ])
    },
    onError: (err) => {
      error.value = readServiceError(err, 'Gagal mengimpor nilai RDM.')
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
