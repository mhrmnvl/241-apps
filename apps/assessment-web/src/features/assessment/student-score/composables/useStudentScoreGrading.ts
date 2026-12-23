import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { studentScoreApi } from '../api/studentScoreApi'
import {
  isAdjusted,
  keepsAdjustment,
} from '../components/studentScoreInputColumns'
import { studentScoreQueryKeys } from '../queryKeys'
import type {
  BulkStudentScoreRecordPayload,
  SaveRosterResult,
  StudentScoreRosterItem,
} from '../types'

export function useStudentScoreGrading(assessmentItemId: Ref<string>) {
  const { can } = useRoleGuard()
  const queryClient = useQueryClient()
  const roster = ref<StudentScoreRosterItem[]>([])
  const formError = ref<string | null>(null)

  const rosterQuery = useQuery({
    queryKey: computed(() =>
      studentScoreQueryKeys.roster(assessmentItemId.value),
    ),
    queryFn: () => studentScoreApi.getRoster(assessmentItemId.value),
    enabled: computed(() => assessmentItemId.value.length > 0),
  })

  watch(
    () => rosterQuery.data.value,
    (data) => {
      const isExamItem =
        data?.assessmentItem.type === 'MIDTERM' ||
        data?.assessmentItem.type === 'FINAL'
      roster.value = (data?.items ?? []).map((row) => ({
        ...row,
        hadAdjustment: isAdjusted(row),
        preservesOriginalScore:
          isExamItem && row.score !== null && row.score !== undefined,
      }))
    },
    { immediate: true },
  )

  watch(
    () => rosterQuery.error.value,
    (error) => {
      if (error) {
        toast.error(
          readServiceError(error, 'Gagal memuat data penilaian.'),
        )
      }
    },
  )

  const saveMutation = useMutation({
    mutationFn: async (payload: {
      assessmentItemId: string
      records: BulkStudentScoreRecordPayload[]
    }) => {
      if (can('student-scores.manage')) {
        return studentScoreApi.bulkUpsertScores(payload)
      }
      return studentScoreApi.bulkUpsertAssignedScores(payload)
    },
    onSuccess: async (_result, variables) => {
      await queryClient.invalidateQueries({
        queryKey: studentScoreQueryKeys.roster(variables.assessmentItemId),
      })
    },
  })

  async function saveRoster(): Promise<SaveRosterResult> {
    formError.value = null
    const records: BulkStudentScoreRecordPayload[] = roster.value
      .filter(
        (row) =>
          (row.score !== null && row.score !== undefined) ||
          keepsAdjustment(row) ||
          (row.note?.trim().length ?? 0) > 0,
      )
      .map((row) => {
        const trimmedNote = row.note?.trim() ?? ''
        return {
          enrollmentId: row.enrollmentId,
          ...(keepsAdjustment(row)
            ? { adjustedScore: row.adjustedScore ?? null }
            : { score: row.score ?? undefined }),
          note: trimmedNote ? trimmedNote : row.scoreId ? '' : undefined,
        }
      })

    if (records.length === 0) {
      return { success: false, empty: true }
    }

    try {
      await saveMutation.mutateAsync({
        assessmentItemId: assessmentItemId.value,
        records,
      })
      return { success: true }
    } catch (error: unknown) {
      const message = readServiceError(
        error,
        'Gagal menyimpan nilai siswa.',
      )
      formError.value = message
      toast.error(message)
      return { success: false, error: message }
    }
  }

  const assessmentItem = computed(
    () => rosterQuery.data.value?.assessmentItem ?? null,
  )

  return {
    assessmentItem,
    roster,
    loading: rosterQuery.isPending,
    isSaving: saveMutation.isPending,
    formError,
    saveRoster,
  }
}
