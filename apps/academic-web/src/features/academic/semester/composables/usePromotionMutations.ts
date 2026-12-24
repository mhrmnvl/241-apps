import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import type { ComputedRef, Ref } from 'vue'
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { semesterApi } from '../api/semesterApi'
import type {
  PromotionPayload,
  PromotionPreviewResponse,
  PromotionResult,
} from '../types'
import { queryKeys } from '@/shared/queryKeys'

export function usePromotionMutations(options: {
  sourceAcademicYearId: Ref<string>
  targetAcademicYearId: Ref<string>
  hasYearPair: ComputedRef<boolean>
  canCopyClassrooms: ComputedRef<boolean>
  buildPayload: () => PromotionPayload
}) {
  const router = useRouter()
  const queryClient = useQueryClient()

  const showConfirmDialog = ref(false)
  const showResultDialog = ref(false)
  const promotionPreview = ref<PromotionPreviewResponse | null>(null)
  const promotionResult = ref<PromotionResult | null>(null)

  const copyClassroomsMutation = useMutation({
    mutationFn: () =>
      semesterApi.copyClassrooms({
        sourceAcademicYearId: options.sourceAcademicYearId.value,
        targetAcademicYearId: options.targetAcademicYearId.value,
      }),
    onSuccess: async (outcome) => {
      const skippedPart =
        outcome.skipped > 0 ? `, ${outcome.skipped} dilewati` : ''
      toast.success(`${outcome.created} kelas berhasil disalin${skippedPart}.`)
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: queryKeys.promotionRecommendations,
        }),
        queryClient.invalidateQueries({
          queryKey: queryKeys.promotionClassrooms,
        }),
      ])
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menyalin kelas.'))
    },
  })

  const previewMutation = useMutation({
    mutationFn: (payload: PromotionPayload) =>
      semesterApi.previewPromotions(payload),
    onSuccess: (preview) => {
      promotionPreview.value = preview
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, 'Gagal memuat ringkasan kenaikan kelas.'),
      )
    },
  })

  const executeMutation = useMutation({
    mutationFn: (payload: PromotionPayload) =>
      semesterApi.executePromotions(payload),
    onSuccess: (result) => {
      promotionResult.value = result
      showResultDialog.value = true
      void queryClient.invalidateQueries({
        queryKey: queryKeys.promotionRecommendations,
      })
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memproses kenaikan kelas.'))
    },
  })

  return {
    showConfirmDialog,
    showResultDialog,
    promotionPreview,
    promotionResult,
    isCopyingClassrooms: computed(() => copyClassroomsMutation.isPending.value),
    isPreviewing: computed(() => previewMutation.isPending.value),
    isPromoting: computed(() => executeMutation.isPending.value),
    copyClassroomsForward: async () => {
      if (!options.hasYearPair.value || !options.canCopyClassrooms.value) return
      await copyClassroomsMutation.mutateAsync().catch(() => undefined)
    },
    openConfirmDialog: () => {
      promotionPreview.value = null
      showConfirmDialog.value = true
      previewMutation.mutate(options.buildPayload())
    },
    executePromotion: async () => {
      showConfirmDialog.value = false
      await executeMutation
        .mutateAsync(options.buildPayload())
        .catch(() => undefined)
    },
    handleDone: () => {
      showResultDialog.value = false
      void router.push('/academic/semester')
    },
  }
}
