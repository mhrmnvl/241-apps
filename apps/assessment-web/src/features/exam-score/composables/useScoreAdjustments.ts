import { computed, ref, watch, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { assessmentErrorMessage } from '@/shared/api/errorMessage'
import { examScoreApi } from '../api/examScoreApi'
import { examScoreQueryKeys } from '../queryKeys'
import type { ExamAdjustmentScope, ExamScore } from '../types'

export function useScoreAdjustments(
  scope: Ref<ExamAdjustmentScope | null>,
  selectedRows: Ref<ExamScore[]>,
) {
  const queryClient = useQueryClient()
  const editing = ref(false)
  const draft = ref<Record<string, string>>({})

  const adjustmentsQuery = useQuery({
    queryKey: computed(() => examScoreQueryKeys.adjustments(scope.value)),
    queryFn: () => examScoreApi.getAdjustments(scope.value!),
    enabled: computed(() => scope.value !== null),
    retry: false,
  })

  watch(
    () => JSON.stringify(scope.value),
    () => {
      editing.value = false
    },
  )

  const adjustments = computed(() =>
    adjustmentsQuery.isError.value
      ? null
      : (adjustmentsQuery.data.value ?? null),
  )

  const adjustedByStudent = computed(
    () =>
      new Map(
        (adjustments.value?.rows ?? []).map((row) => [
          row.studentId,
          row.adjustedScore ?? null,
        ]),
      ),
  )

  const saveMutation = useMutation({
    mutationFn: async (currentScope: ExamAdjustmentScope) => {
      const scores = selectedRows.value.map((row) => {
        const value = (draft.value[row.studentId] ?? '').trim()
        return {
          studentId: row.studentId,
          adjustedScore: value === '' ? null : Math.min(100, Number(value)),
        }
      })
      await examScoreApi.saveAdjustments(currentScope, scores)
    },
    onSuccess: async (_data, currentScope) => {
      toast.success('Nilai ubah disimpan.')
      editing.value = false
      await queryClient.invalidateQueries({
        queryKey: examScoreQueryKeys.adjustments(currentScope),
      })
    },
    onError: (error: unknown) => {
      toast.error(assessmentErrorMessage(error, 'Gagal menyimpan nilai ubah.'))
    },
  })

  function startEditing() {
    draft.value = Object.fromEntries(
      selectedRows.value.map((row) => {
        const adjusted = adjustedByStudent.value.get(row.studentId)
        return [
          row.studentId,
          adjusted === null || adjusted === undefined ? '' : String(adjusted),
        ]
      }),
    )
    editing.value = true
  }

  async function saveAdjustments() {
    if (!scope.value) return
    await saveMutation.mutateAsync(scope.value)
  }

  return {
    adjustments,
    adjustedByStudent,
    editing,
    draft,
    saving: saveMutation.isPending,
    startEditing,
    saveAdjustments,
  }
}
