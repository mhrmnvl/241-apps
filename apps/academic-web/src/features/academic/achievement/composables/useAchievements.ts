import { computed, ref, watch } from 'vue'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  classroomApi,
  studentEnrollmentApi,
} from '@/features/academic/classroom'
import { semesterApi } from '@/features/academic/semester'
import { achievementApi } from '../api/achievementApi'
import { queryKeys } from '@/shared/queryKeys'

const KEY = ['academic', 'achievements'] as const

export function useAchievements() {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()

  const canReadSemesters = computed(() => can('semesters.read'))
  const canReadClassrooms = computed(() => can('classrooms.read'))
  const canReadEnrollments = computed(() => can('enrollments.read'))
  const canReadFields = computed(() => can('competition-fields.read'))
  const canReadLevels = computed(() => can('competition-levels.read'))
  const canCreate = computed(() => can('achievements.create'))
  const canUpdate = computed(() => can('achievements.update'))
  const canDelete = computed(() => can('achievements.delete'))

  const semesterId = ref('')

  const semestersQuery = useQuery({
    queryKey: queryKeys.semestersAll,
    queryFn: () => semesterApi.list(),
    enabled: canReadSemesters,
  })

  watch(
    () => semestersQuery.data.value,
    (list) => {
      if (semesterId.value || !list?.length) return
      const current = findActive(list)
      if (current) semesterId.value = current.id
    },
    { immediate: true },
  )

  const classroomsQuery = useQuery({
    queryKey: queryKeys.classroomsAll,
    queryFn: () => classroomApi.list(),
    enabled: canReadClassrooms,
  })

  const fieldsQuery = useQuery({
    queryKey: queryKeys.competitionFieldsAll,
    queryFn: () => achievementApi.fields(),
    enabled: canReadFields,
  })

  const levelsQuery = useQuery({
    queryKey: queryKeys.competitionLevelsAll,
    queryFn: () => achievementApi.levels(),
    enabled: canReadLevels,
  })

  const listQuery = useQuery({
    queryKey: computed(() => [...KEY, semesterId.value]),
    queryFn: () => achievementApi.list(semesterId.value),
    enabled: computed(() => Boolean(semesterId.value)),
  })

  const enrollmentsQuery = useQuery({
    queryKey: computed(() => ['academic', 'enrollments', semesterId.value]),
    queryFn: () => studentEnrollmentApi.list({ semesterId: semesterId.value }),
    enabled: computed(
      () => canReadEnrollments.value && Boolean(semesterId.value),
    ),
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => achievementApi.remove(id),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: KEY })
    },
  })

  const markMutation = useMutation({
    mutationFn: ({ ids, isPublic }: { ids: string[]; isPublic: boolean }) =>
      achievementApi.setPublic(ids, isPublic),
    onSettled: () => queryClient.invalidateQueries({ queryKey: KEY }),
  })

  const semesters = computed(() => semestersQuery.data.value ?? [])
  const classrooms = computed(() => classroomsQuery.data.value ?? [])
  const semesterClassrooms = computed(() => {
    const yearId = semesters.value.find(
      (s) => s.id === semesterId.value,
    )?.academicYearId
    return classrooms.value
      .filter((c) => !yearId || c.academicYearId === yearId)
      .sort((a, b) => a.code.localeCompare(b.code, 'id', { numeric: true }))
  })

  function invalidate() {
    void queryClient.invalidateQueries({ queryKey: KEY })
  }

  return {
    semesterId,
    semesters,
    classrooms,
    semesterClassrooms,
    enrollments: computed(() => enrollmentsQuery.data.value ?? []),
    fields: computed(() => fieldsQuery.data.value ?? []),
    levels: computed(() => levelsQuery.data.value ?? []),
    items: computed(() => listQuery.data.value ?? []),
    isLoading: computed(
      () => listQuery.isPending.value && Boolean(semesterId.value),
    ),
    isError: computed(
      () => semestersQuery.isError.value || listQuery.isError.value,
    ),
    isFetching: computed(
      () => semestersQuery.isFetching.value || listQuery.isFetching.value,
    ),
    refetch: () =>
      semestersQuery.isError.value
        ? semestersQuery.refetch()
        : listQuery.refetch(),
    canReadSemesters,
    canReadEnrollments,
    canReadFields,
    canReadLevels,
    canCreate,
    canUpdate,
    canDelete,
    deleteAchievement: deleteMutation.mutateAsync,
    setAchievementsPublic: markMutation.mutateAsync,
    isMarking: markMutation.isPending,
    invalidate,
  }
}
