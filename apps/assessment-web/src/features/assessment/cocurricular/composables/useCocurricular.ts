import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useScopedClassrooms } from '@/features/lookup/classroom'
import { EVERY_CLASSROOM } from '@/features/lookup/teaching-assignment'
import { assessmentErrorMessage } from '@/shared/api/errorMessage'
import { cocurricularApi } from '../api/cocurricularApi'
import { cocurricularQueryKeys } from '../queryKeys'
import type { CocurricularActivityValues } from '../schemas/cocurricularActivitySchema'
import type {
  CocurricularActivity,
  CocurricularDetail,
  CocurricularLevel,
  CocurricularStudent,
} from '../types'

const BASE = '/cocurricular'

export function useCocurricular() {
  const route = useRoute()
  const router = useRouter()
  const queryClient = useQueryClient()

  const scope = useScopedClassrooms(
    'cocurricular',
    cocurricularApi.classrooms,
    {
      autoSelectSingle: true,
    },
  )

  const classroomId = computed(() =>
    scope.selectedClassroomId.value === EVERY_CLASSROOM
      ? ''
      : scope.selectedClassroomId.value,
  )

  const dimensionsQuery = useQuery({
    queryKey: cocurricularQueryKeys.dimensions,
    queryFn: () => cocurricularApi.dimensions(),
    staleTime: 10 * 60_000,
  })
  const dimensions = computed(() => dimensionsQuery.data.value ?? [])

  const detailQuery = useQuery({
    queryKey: computed(() =>
      cocurricularQueryKeys.detail(
        classroomId.value,
        scope.selectedSemesterId.value,
      ),
    ),
    queryFn: () =>
      cocurricularApi.detail(
        classroomId.value,
        scope.selectedSemesterId.value || undefined,
      ),
    enabled: computed(
      () =>
        classroomId.value.length > 0 &&
        (!scope.canSemesters.value ||
          scope.selectedSemesterId.value.length > 0),
    ),
  })

  const detail = computed(() => detailQuery.data.value ?? null)
  const canManage = computed(() => detail.value?.canManage ?? false)
  const activities = computed(() => detail.value?.activities ?? [])
  const allStudents = computed(() => detail.value?.students ?? [])

  const openActivityId = computed(() => {
    const raw = route.query.activity
    const value = Array.isArray(raw) ? raw[0] : raw
    return typeof value === 'string' && value !== '' ? value : null
  })
  const openActivity = computed(
    () => activities.value.find((a) => a.id === openActivityId.value) ?? null,
  )

  const draft = ref<Record<string, CocurricularLevel | null>>({})
  const dirty = computed(() => Object.keys(draft.value).length > 0)

  watch([scope.selectedSemesterId, classroomId], () => {
    draft.value = {}
    if (openActivityId.value) void router.replace({ path: BASE })
  })

  watch(openActivityId, () => {
    draft.value = {}
  })

  function setDetailCache(next: CocurricularDetail) {
    queryClient.setQueryData(
      cocurricularQueryKeys.detail(
        classroomId.value,
        scope.selectedSemesterId.value,
      ),
      next,
    )
  }

  function levelOf(row: CocurricularStudent): CocurricularLevel | null {
    const edited = draft.value[row.enrollmentId]
    if (edited !== undefined) return edited
    return openActivityId.value
      ? (row.levels[openActivityId.value] ?? null)
      : null
  }

  function setLevel(row: CocurricularStudent, level: CocurricularLevel | null) {
    const stored = openActivityId.value
      ? (row.levels[openActivityId.value] ?? null)
      : null
    const next = { ...draft.value }
    if (stored === level) delete next[row.enrollmentId]
    else next[row.enrollmentId] = level
    draft.value = next
  }

  const saveScoresMutation = useMutation({
    mutationFn: async () =>
      cocurricularApi.saveScores(
        openActivityId.value!,
        Object.entries(draft.value).map(([enrollmentId, level]) => ({
          enrollmentId,
          level,
        })),
      ),
    onSuccess: (next) => {
      setDetailCache(next)
      draft.value = {}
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
            classroomId.value,
            params.values,
            scope.selectedSemesterId.value || undefined,
          ),
    onSuccess: (next) => {
      setDetailCache(next)
    },
    onError: (error: unknown) => {
      toast.error(assessmentErrorMessage(error, 'Gagal menyimpan kegiatan.'))
    },
  })

  async function deleteActivity(activity: CocurricularActivity) {
    const next = await cocurricularApi.deleteActivity(activity.id)
    setDetailCache(next)
    toast.success('Kegiatan dihapus.')
  }

  function scoredCount(activity: CocurricularActivity) {
    return allStudents.value.filter((s) => Boolean(s.levels[activity.id]))
      .length
  }

  return {
    ...scope,
    classroomId,
    dimensions,
    canManage,
    activities,
    allStudents,
    openActivityId,
    openActivity,
    dirty,
    loading: computed(
      () => classroomId.value.length > 0 && detailQuery.isFetching.value,
    ),
    saving: computed(
      () =>
        saveScoresMutation.isPending.value ||
        saveActivityMutation.isPending.value,
    ),
    levelOf,
    setLevel,
    scoredCount,
    saveScores: () =>
      openActivityId.value ? saveScoresMutation.mutateAsync() : undefined,
    saveActivity: (
      editing: CocurricularActivity | null,
      values: CocurricularActivityValues,
    ) => saveActivityMutation.mutateAsync({ editing, values }),
    deleteActivity,
  }
}
