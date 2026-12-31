import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { curriculumApi } from '@/features/academic/curriculum'
import { curriculumSubjectApi } from '@/features/academic/curriculum-subject'
import { gradeAcademicYearApi } from '@/features/academic/grade'
import { GRADE_ACADEMIC_YEARS_QUERY_KEY } from '@/features/academic/grade/composables/useGrades'
import { subjectApi } from '@/features/academic/subject'
import { queryKeys } from '@/shared/queryKeys'
import type { TeachingAssignmentSubjectOption } from '../types'

export function useAssignableSubjects(
  enabled: () => boolean,
  academicYearId: () => string | undefined,
  gradeIds: () => string[],
) {
  const { can } = useRoleGuard()
  const canReadCurriculum = computed(
    () => can('curricula.read') && can('curriculum-subjects.read'),
  )
  const canReadSubjects = computed(() => can('subjects.read'))
  const scoped = computed(
    () =>
      canReadCurriculum.value &&
      Boolean(academicYearId()) &&
      gradeIds().length > 0,
  )
  const assignments = useQuery({
    queryKey: computed(() => [
      ...GRADE_ACADEMIC_YEARS_QUERY_KEY,
      academicYearId(),
    ]),
    queryFn: () => gradeAcademicYearApi.list(academicYearId()),
    enabled: computed(() => enabled() && scoped.value),
  })
  const curriculumIds = computed(() => {
    if (!scoped.value) return [null]
    const byGrade = new Map(
      assignments.data.value?.map((row) => [row.gradeId, row.curriculumId]),
    )
    return [...new Set(gradeIds().map((id) => byGrade.get(id) ?? null))].sort()
  })
  const canLoadSubjects = computed(
    () => canReadCurriculum.value || canReadSubjects.value,
  )
  const subjects = useQuery({
    queryKey: computed(() => [
      ...queryKeys.teachingAssignmentsAssignableSubjects,
      curriculumIds.value,
      canReadCurriculum.value,
      canReadSubjects.value,
    ]),
    enabled: computed(
      () =>
        enabled() &&
        canLoadSubjects.value &&
        (!scoped.value || assignments.isSuccess.value),
    ),
    queryFn: async (): Promise<TeachingAssignmentSubjectOption[]> => {
      const ids = curriculumIds.value
      const fallback =
        ids.includes(null) && canReadCurriculum.value
          ? findActive(await curriculumApi.list().catch(() => []))?.id
          : undefined
      const requests = [...new Set(ids.map((id) => id ?? fallback))].map(
        async (id) => {
          if (id)
            return (await curriculumSubjectApi.list(id)).map(
              (row) => row.subject,
            )
          return canReadSubjects.value ? subjectApi.list() : []
        },
      )
      const [first, ...rest] = await Promise.all(requests)
      const lists = rest.map((items) => new Set(items.map((item) => item.id)))
      return (first ?? [])
        .filter((subject) => lists.every((list) => list.has(subject.id)))
        .sort((a, b) => a.name.localeCompare(b.name, 'id'))
    },
  })
  const ready = computed(
    () =>
      (!scoped.value || assignments.isSuccess.value) &&
      subjects.isSuccess.value,
  )
  return {
    subjects: computed(() => (ready.value ? (subjects.data.value ?? []) : [])),
    ready,
    failed: computed(
      () =>
        (scoped.value && assignments.isError.value) || subjects.isError.value,
    ),
    blocked: computed(() => canLoadSubjects.value && !ready.value),
  }
}
