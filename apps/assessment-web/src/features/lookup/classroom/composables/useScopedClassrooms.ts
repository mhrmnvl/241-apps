import { computed, ref, watch } from 'vue'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { semesterApi } from '@/features/lookup/semester'
import {
  EVERY_CLASSROOM,
  EVERY_GRADE,
} from '@/features/lookup/teaching-assignment'
import { loadFailure } from '@/shared/api/loadFailure'
import { buildGradeFilterOptions, filterClassroomsByGrade } from '../utils'
import { queryKeys } from '@/shared/queryKeys'

export interface ScopedClassroomOption {
  id: string
  code: string
  name?: string | null
  gradeId?: string | null
  gradeName?: string | null
  gradeLevel?: number | null
}

export interface ScopedClassroom extends ScopedClassroomOption {
  name: string | null
  grade: { level: number; name: string } | null
}

export function toScopedClassrooms(
  list: ScopedClassroomOption[],
): ScopedClassroom[] {
  return list.map((c) => ({
    ...c,
    name: c.name ?? null,
    grade:
      c.gradeName == null
        ? null
        : { level: c.gradeLevel ?? 0, name: c.gradeName },
  }))
}

export function useScopedClassrooms(
  scopeKey: string,
  fetchClassrooms: (semesterId: string) => Promise<ScopedClassroomOption[]>,
  options?: { autoSelectSingle?: boolean },
) {
  const { can } = useRoleGuard()
  const canSemesters = computed(() => can('semesters.read'))

  const selectedSemesterId = ref('')
  const selectedGradeId = ref(EVERY_GRADE)
  const initialClassroom =
    typeof window !== 'undefined'
      ? (new URLSearchParams(window.location.search).get('classroomId') ??
        EVERY_CLASSROOM)
      : EVERY_CLASSROOM
  const selectedClassroomId = ref(initialClassroom)

  const semestersQuery = useQuery({
    queryKey: queryKeys.scopedClassroomsSemesters,
    queryFn: () => semesterApi.listAll(),
    enabled: canSemesters,
  })
  const semesters = computed(() => semestersQuery.data.value ?? [])

  watch(
    semesters,
    (list) => {
      if (list.length === 0 || selectedSemesterId.value) return
      const active = findActive(list)
      if (active) selectedSemesterId.value = active.id
    },
    { immediate: true },
  )

  const classroomsQuery = useQuery({
    queryKey: computed(
      () =>
        [
          'lookup',
          'scoped-classrooms',
          scopeKey,
          selectedSemesterId.value,
        ] as const,
    ),
    queryFn: async () =>
      toScopedClassrooms(await fetchClassrooms(selectedSemesterId.value)),
    enabled: computed(
      () => !canSemesters.value || selectedSemesterId.value.length > 0,
    ),
  })

  const classrooms = computed(() => classroomsQuery.data.value ?? [])
  const gradeOptions = computed(() =>
    buildGradeFilterOptions(
      classrooms.value,
      new Set(classrooms.value.map((c) => c.id)),
    ),
  )
  const classroomOptions = computed(() =>
    filterClassroomsByGrade(
      classrooms.value,
      selectedGradeId.value,
      EVERY_GRADE,
    ),
  )
  const targetClassrooms = computed(() =>
    selectedClassroomId.value === EVERY_CLASSROOM
      ? classroomOptions.value
      : classroomOptions.value.filter(
          (c) => c.id === selectedClassroomId.value,
        ),
  )

  watch(selectedSemesterId, (next, prev) => {
    if (prev && next !== prev) {
      selectedGradeId.value = EVERY_GRADE
      selectedClassroomId.value = EVERY_CLASSROOM
    }
  })

  watch(
    [classroomOptions, () => classroomsQuery.isFetching.value],
    ([list, fetching]) => {
      if (
        options?.autoSelectSingle &&
        selectedClassroomId.value === EVERY_CLASSROOM &&
        selectedGradeId.value === EVERY_GRADE &&
        list.length === 1 &&
        list[0]
      ) {
        selectedGradeId.value = list[0].gradeId ?? EVERY_GRADE
        selectedClassroomId.value = list[0].id
        return
      }
      if (classroomsQuery.isPending.value || fetching) return
      if (
        selectedGradeId.value !== EVERY_GRADE &&
        !gradeOptions.value.some((g) => g.value === selectedGradeId.value)
      ) {
        selectedGradeId.value = EVERY_GRADE
      }
      if (
        selectedClassroomId.value !== EVERY_CLASSROOM &&
        !list.some((c) => c.id === selectedClassroomId.value)
      ) {
        selectedClassroomId.value = EVERY_CLASSROOM
      }
    },
    { immediate: true },
  )

  return {
    failure: loadFailure(semestersQuery, classroomsQuery),
    canSemesters,
    semesters,
    classrooms,
    gradeOptions,
    classroomOptions,
    targetClassrooms,
    selectedSemesterId,
    selectedGradeId,
    selectedClassroomId,
    loadingSemesters: semestersQuery.isPending,
    loadingClassrooms: classroomsQuery.isPending,
  }
}
