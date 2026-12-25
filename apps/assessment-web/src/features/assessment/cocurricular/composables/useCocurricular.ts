import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useQuery } from '@tanstack/vue-query'
import { useScopedClassrooms } from '@/features/lookup/classroom'
import { EVERY_CLASSROOM } from '@/features/lookup/teaching-assignment'
import { loadFailure } from '@/shared/api/loadFailure'
import { cocurricularApi } from '../api/cocurricularApi'
import { cocurricularQueryKeys } from '../queryKeys'
import type {
  CocurricularActivity,
  CocurricularLevel,
  CocurricularStudent,
} from '../types'
import { useCocurricularMutations } from './useCocurricularMutations'

const BASE = '/cocurricular'

export function useCocurricular() {
  const route = useRoute()
  const router = useRouter()

  const scope = useScopedClassrooms(
    'cocurricular',
    cocurricularApi.classrooms,
    { autoSelectSingle: true },
  )

  watch(
    () => route.params?.classroomId,
    (param) => {
      if (typeof param === 'string' && param) {
        scope.selectedClassroomId.value = param
      }
    },
    { immediate: true },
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
  const isLocked = computed(() => detail.value?.isLocked ?? false)
  const canManage = computed(
    () => Boolean(detail.value?.canManage) && !isLocked.value,
  )
  const activities = computed(() => detail.value?.activities ?? [])
  const allStudents = computed(() => detail.value?.students ?? [])

  const openActivityId = computed(() => {
    const raw = route.query?.activity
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
    if (openActivityId.value) void router.replace({ path: route.path || BASE })
  })

  watch(openActivityId, () => {
    draft.value = {}
  })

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

  const mutations = useCocurricularMutations({
    classroomId,
    semesterId: scope.selectedSemesterId,
    openActivityId,
    draft,
  })

  function scoredCount(activity: CocurricularActivity) {
    return allStudents.value.filter((s) => Boolean(s.levels[activity.id]))
      .length
  }

  return {
    ...scope,
    failure: loadFailure(scope.failure, detailQuery),
    classroomId,
    dimensions,
    isLocked,
    canManage,
    activities,
    allStudents,
    openActivityId,
    openActivity,
    dirty,
    loading: computed(
      () => classroomId.value.length > 0 && detailQuery.isFetching.value,
    ),
    levelOf,
    setLevel,
    scoredCount,
    ...mutations,
  }
}
