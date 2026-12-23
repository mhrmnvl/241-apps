import { computed, type Ref } from 'vue'
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { homeroomKeys } from '@/features/assessment/homeroom/queryKeys'
import { assessmentErrorMessage } from '@/shared/api/errorMessage'
import { cocurricularApi } from '../api/cocurricularApi'
import { cocurricularQueryKeys } from '../queryKeys'
import type { CocurricularActivityValues } from '../schemas/cocurricularActivitySchema'
import type {
  CocurricularActivity,
  CocurricularDetail,
  CocurricularLevel,
} from '../types'

export function useCocurricularMutations(options: {
  classroomId: Ref<string>
  semesterId: Ref<string>
  openActivityId: Ref<string | null>
  draft: Ref<Record<string, CocurricularLevel | null>>
}) {
  const queryClient = useQueryClient()

  function setDetailCache(next: CocurricularDetail) {
    queryClient.setQueryData(
      cocurricularQueryKeys.detail(
        options.classroomId.value,
        options.semesterId.value,
      ),
      next,
    )
  }

  const saveScoresMutation = useMutation({
    mutationFn: async () =>
      cocurricularApi.saveScores(
        options.openActivityId.value!,
        Object.entries(options.draft.value).map(([enrollmentId, level]) => ({
          enrollmentId,
          level,
        })),
      ),
    onSuccess: (next) => {
      setDetailCache(next)
      options.draft.value = {}
      toast.success('Nilai kokurikuler disimpan.')
    },
    onError: (error: unknown) => {
      toast.error(
        assessmentErrorMessage(error, 'Gagal menyimpan nilai kokurikuler.'),
      )
    },
  })

  const saveActivityMutation = useMutation({
    mutationFn: async (params: {
      editing: CocurricularActivity | null
      values: CocurricularActivityValues
    }) =>
      params.editing
        ? cocurricularApi.updateActivity(params.editing.id, params.values)
        : cocurricularApi.createActivity(
            options.classroomId.value,
            params.values,
            options.semesterId.value || undefined,
          ),
    onSuccess: (next) => setDetailCache(next),
    onError: (error: unknown) => {
      toast.error(assessmentErrorMessage(error, 'Gagal menyimpan kegiatan.'))
    },
  })

  const submitActivityMutation = useMutation({
    mutationFn: (activity: CocurricularActivity) =>
      cocurricularApi.submitActivity(activity.id),
    onSuccess: async (next, activity) => {
      setDetailCache(next)
      toast.success(`Nilai ${activity.dimension} berhasil dikirim.`)
      await queryClient.invalidateQueries({ queryKey: homeroomKeys.all })
    },
    onError: (error: unknown) => {
      toast.error(assessmentErrorMessage(error, 'Gagal mengirim nilai.'))
    },
  })

  const submitAllMutation = useMutation({
    mutationFn: () =>
      cocurricularApi.submitClassroom(
        options.classroomId.value,
        options.semesterId.value || undefined,
      ),
    onSuccess: async (next) => {
      setDetailCache(next)
      toast.success('Semua nilai kokurikuler berhasil dikirim.')
      await queryClient.invalidateQueries({ queryKey: homeroomKeys.all })
    },
    onError: (error: unknown) => {
      toast.error(
        assessmentErrorMessage(error, 'Gagal mengirim nilai kokurikuler.'),
      )
    },
  })

  async function deleteActivity(activity: CocurricularActivity) {
    try {
      setDetailCache(await cocurricularApi.deleteActivity(activity.id))
      toast.success('Kegiatan dihapus.')
    } catch (error: unknown) {
      toast.error(assessmentErrorMessage(error, 'Gagal menghapus kegiatan.'))
      throw error
    }
  }

  return {
    saving: computed(
      () =>
        saveScoresMutation.isPending.value ||
        saveActivityMutation.isPending.value,
    ),
    submitting: computed(
      () =>
        submitActivityMutation.isPending.value ||
        submitAllMutation.isPending.value,
    ),
    saveScores: () =>
      options.openActivityId.value
        ? saveScoresMutation.mutateAsync()
        : undefined,
    saveActivity: (
      editing: CocurricularActivity | null,
      values: CocurricularActivityValues,
    ) => saveActivityMutation.mutateAsync({ editing, values }),
    submitActivity: (activity: CocurricularActivity) =>
      submitActivityMutation.mutate(activity),
    submitAll: () => submitAllMutation.mutate(),
    deleteActivity,
  }
}
