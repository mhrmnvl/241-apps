import { computed, ref, watch } from 'vue'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { useQuery } from '@tanstack/vue-query'
import { useAuthSession, useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  buildGradeFilterOptions,
  filterClassroomsByGrade,
  type ScopedClassroom,
  type ScopedClassroomOption,
} from '@/features/lookup/classroom'
import { semesterApi } from '@/features/lookup/semester'
import {
  EVERY_CLASSROOM,
  EVERY_GRADE,
} from '@/features/lookup/teaching-assignment'
import { loadFailure } from '@/shared/api/loadFailure'
import { homeroomApi } from '../api/homeroomApi'
import { queryKeys } from '@/shared/queryKeys'

const sharedSemesterId = ref('')
const sharedGradeId = ref(EVERY_GRADE)
const sharedClassroomId = ref(EVERY_CLASSROOM)
const initializedUserId = ref<string | null>(null)
const defaultApplied = ref(false)

function toScopedClassrooms(list: ScopedClassroomOption[]): ScopedClassroom[] {
  return list.map((c) => ({
    ...c,
    name: c.name ?? null,
    grade:
      c.gradeName == null
        ? null
        : { level: c.gradeLevel ?? 0, name: c.gradeName },
  }))
}

export function useHomeroomSharedScope() {
  const { user } = useAuthSession()
  const { can } = useRoleGuard()
  const canReadAll = computed(() => can('homeroom-records.read-all'))
  const canSemesters = computed(() => can('semesters.read'))

  watch(
    () => user?.value?.id ?? null,
    (nextId) => {
      if (nextId === initializedUserId.value) return
      initializedUserId.value = nextId
      sharedSemesterId.value = ''
      sharedGradeId.value = EVERY_GRADE
      sharedClassroomId.value = EVERY_CLASSROOM
      defaultApplied.value = false
    },
    { immediate: true },
  )

  const semestersQuery = useQuery({
    queryKey: queryKeys.scopedClassroomsSemesters,
    queryFn: () => semesterApi.listAll(),
    enabled: canSemesters,
  })
  const semesters = computed(() => semestersQuery.data.value ?? [])

  watch(
    semesters,
    (list) => {
      if (list.length === 0 || sharedSemesterId.value) return
      const active = findActive(list)
      if (active) sharedSemesterId.value = active.id
    },
    { immediate: true },
  )

  const semesterReady = computed(
    () => !canSemesters.value || sharedSemesterId.value.length > 0,
  )

  const classroomsQuery = useQuery({
    queryKey: computed(
      () =>
        [
          'lookup',
          'scoped-classrooms',
          canReadAll.value ? 'homeroom-shared-all' : 'homeroom-shared-mine',
          sharedSemesterId.value,
        ] as const,
    ),
    queryFn: async () =>
      toScopedClassrooms(
        await homeroomApi.getClassrooms(
          sharedSemesterId.value || undefined,
          canReadAll.value ? undefined : { mineOnly: true },
        ),
      ),
    enabled: semesterReady,
  })

  const myClassroomsQuery = useQuery({
    queryKey: computed(
      () => ['homeroom', 'sidebar-classrooms', sharedSemesterId.value] as const,
    ),
    queryFn: () =>
      homeroomApi.getClassrooms(sharedSemesterId.value || undefined, {
        mineOnly: true,
      }),
    enabled: computed(() => canReadAll.value && semesterReady.value),
    staleTime: 2 * 60_000,
  })

  const classrooms = computed(() => classroomsQuery.data.value ?? [])
  const gradeOptions = computed(() =>
    buildGradeFilterOptions(
      classrooms.value,
      new Set(classrooms.value.map((c) => c.id)),
    ),
  )
  const classroomOptions = computed(() =>
    filterClassroomsByGrade(classrooms.value, sharedGradeId.value, EVERY_GRADE),
  )
  const targetClassrooms = computed(() =>
    sharedClassroomId.value === EVERY_CLASSROOM
      ? classroomOptions.value
      : classroomOptions.value.filter((c) => c.id === sharedClassroomId.value),
  )

  watch(sharedSemesterId, (next, prev) => {
    if (prev && next !== prev) {
      sharedGradeId.value = EVERY_GRADE
      sharedClassroomId.value = EVERY_CLASSROOM
    }
  })

  watch(sharedGradeId, () => {
    if (
      sharedClassroomId.value !== EVERY_CLASSROOM &&
      !classroomOptions.value.some((c) => c.id === sharedClassroomId.value)
    ) {
      sharedClassroomId.value = EVERY_CLASSROOM
    }
  })

  watch(
    [
      classrooms,
      () => myClassroomsQuery.data.value,
      () => classroomsQuery.isPending.value,
      () => classroomsQuery.isFetching.value,
      () => myClassroomsQuery.isPending.value,
    ],
    ([all, mine, pending, fetching, minePending]) => {
      if (pending || fetching) return
      if (!canReadAll.value) {
        if (
          sharedClassroomId.value === EVERY_CLASSROOM ||
          !all.some((c) => c.id === sharedClassroomId.value)
        ) {
          const first = all[0]
          sharedGradeId.value = first?.gradeId ?? EVERY_GRADE
          sharedClassroomId.value = first?.id ?? EVERY_CLASSROOM
        }
        return
      }
      if (!defaultApplied.value) {
        if (minePending) return
        defaultApplied.value = true
        if (sharedClassroomId.value === EVERY_CLASSROOM) {
          const own = mine?.[0]
          const match = own ? all.find((c) => c.id === own.id) : undefined
          if (match) {
            sharedGradeId.value = match.gradeId ?? EVERY_GRADE
            sharedClassroomId.value = match.id
            return
          }
        }
      }
      if (
        sharedGradeId.value !== EVERY_GRADE &&
        !gradeOptions.value.some((g) => g.value === sharedGradeId.value)
      ) {
        sharedGradeId.value = EVERY_GRADE
      }
      if (
        sharedClassroomId.value !== EVERY_CLASSROOM &&
        !classroomOptions.value.some((c) => c.id === sharedClassroomId.value)
      ) {
        sharedClassroomId.value = EVERY_CLASSROOM
      }
    },
    { immediate: true },
  )

  return {
    failure: loadFailure(semestersQuery, classroomsQuery),
    showFilters: canReadAll,
    canSemesters,
    semesters,
    classrooms,
    gradeOptions,
    classroomOptions,
    targetClassrooms,
    selectedSemesterId: sharedSemesterId,
    selectedGradeId: sharedGradeId,
    selectedClassroomId: sharedClassroomId,
    loadingSemesters: semestersQuery.isPending,
    loadingClassrooms: classroomsQuery.isPending,
  }
}
