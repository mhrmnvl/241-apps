import { computed, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import {
  finalScoreApi,
  finalScoreKeys,
} from '@/features/assessment/final-score'
import { rdmApi, rdmKeys } from '@/features/assessment/rdm'
import type { TeachingAssignment } from '@/features/lookup/teaching-assignment'
import { notifyAssessmentError } from '@/shared/api/errorMessage'
import { teachingQueryKeys } from '../queryKeys'

export function useTeachingAssessment(assignment: Ref<TeachingAssignment>) {
  const { can } = useRoleGuard()
  const queryClient = useQueryClient()

  const finalScoreQuery = useQuery({
    queryKey: computed(() =>
      teachingQueryKeys.finalScore(
        assignment.value.classroomId,
        assignment.value.subjectId,
        assignment.value.semesterId,
      ),
    ),
    queryFn: () =>
      finalScoreApi.getSubject(
        assignment.value.classroomId,
        assignment.value.subjectId,
        assignment.value.semesterId,
      ),
    enabled: computed(() => can('student-scores.read')),
  })

  const subjectData = computed(
    () => finalScoreQuery.data.value?.subject ?? null,
  )
  const isLocked = computed(() => finalScoreQuery.data.value?.isLocked ?? false)
  const canSubmit = computed(
    () =>
      can('student-scores.update') && Boolean(subjectData.value?.canEditManual),
  )
  const canRdm = computed(() => can('assessment-items.rdm'))
  const rdmAccountQuery = useQuery({
    queryKey: rdmKeys.account(),
    queryFn: () => rdmApi.getAccount(),
    enabled: canRdm,
    retry: false,
  })
  const rdmConfigured = computed(
    () => rdmAccountQuery.data.value?.configured ?? false,
  )

  const submissionBadge = computed<{
    label: string
    variant: 'success' | 'warning' | 'destructive' | 'secondary'
  } | null>(() => {
    if (!subjectData.value) return null
    if (isLocked.value) return { label: 'Terkunci', variant: 'secondary' }
    if (subjectData.value.hasUnsentChanges) {
      return { label: 'Perlu Kirim Ulang', variant: 'warning' }
    }
    if (subjectData.value.submission) {
      return { label: 'Terkirim', variant: 'success' }
    }
    return { label: 'Belum Terkirim', variant: 'destructive' }
  })

  const submitMutation = useMutation({
    mutationFn: () =>
      finalScoreApi.submit(
        assignment.value.classroomId,
        assignment.value.subjectId,
        assignment.value.semesterId,
      ),
    onSuccess: async () => {
      toast.success('Nilai berhasil dikirim ke wali kelas.')
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: teachingQueryKeys.finalScore(
            assignment.value.classroomId,
            assignment.value.subjectId,
            assignment.value.semesterId,
          ),
        }),
        queryClient.invalidateQueries({ queryKey: finalScoreKeys.all }),
      ])
    },
    onError: (err) => notifyAssessmentError(err, 'Gagal mengirim nilai.'),
  })

  async function invalidateScore() {
    await queryClient.invalidateQueries({
      queryKey: teachingQueryKeys.finalScore(
        assignment.value.classroomId,
        assignment.value.subjectId,
        assignment.value.semesterId,
      ),
    })
  }

  return {
    finalScoreQuery,
    subjectData,
    isLocked,
    canSubmit,
    canRdm,
    rdmConfigured,
    submissionBadge,
    submitting: submitMutation.isPending,
    submitScores: () => submitMutation.mutateAsync(),
    invalidateScore,
  }
}
