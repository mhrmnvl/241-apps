import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import {
  ACADEMIC_YEARS_QUERY_KEY,
  academicYearApi,
} from '@/features/academic/academic-year'
import {
  CURRICULA_QUERY_KEY,
  curriculumApi,
} from '@/features/academic/curriculum'
import { gradeAcademicYearApi } from '../api/gradeAcademicYearApi'
import { GRADE_ACADEMIC_YEARS_QUERY_KEY } from '../composables/useGrades'
import type { GradeAcademicYear } from '../types'

export const NO_CURRICULUM = '__none__'

export function useGradeCurriculumAssignments(
  gradeId: () => string,
  open: () => boolean,
) {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()

  const canReadAssignments = computed(
    () => can('curricula.read') && can('academic-years.read'),
  )
  const canUpdateAssignments = computed(() => can('curricula.update'))
  const isEnabled = computed(() => open() && canReadAssignments.value)

  const yearsQuery = useQuery({
    queryKey: ACADEMIC_YEARS_QUERY_KEY,
    queryFn: () => academicYearApi.list(),
    enabled: isEnabled,
  })

  const curriculaQuery = useQuery({
    queryKey: [...CURRICULA_QUERY_KEY, 'all'],
    queryFn: () => curriculumApi.list(),
    enabled: isEnabled,
  })

  const assignmentsQuery = useQuery({
    queryKey: GRADE_ACADEMIC_YEARS_QUERY_KEY,
    queryFn: () => gradeAcademicYearApi.list(),
    enabled: isEnabled,
  })

  const assignmentByAY = computed(() => {
    const map: Record<string, GradeAcademicYear> = {}
    const currentGradeId = gradeId()
    for (const item of assignmentsQuery.data.value ?? []) {
      if (item.gradeId === currentGradeId) map[item.academicYearId] = item
    }
    return map
  })

  const pendingCurriculum = ref<Record<string, string>>({})
  const savingCurriculum = ref<Record<string, boolean>>({})

  watch(
    () => [open(), gradeId()] as const,
    () => {
      pendingCurriculum.value = {}
    },
  )

  function currentValue(academicYearId: string): string {
    const pending = pendingCurriculum.value[academicYearId]
    if (pending !== undefined) return pending
    return assignmentByAY.value[academicYearId]?.curriculumId ?? NO_CURRICULUM
  }

  function hasPending(academicYearId: string): boolean {
    const pending = pendingCurriculum.value[academicYearId]
    if (pending === undefined) return false
    const current =
      assignmentByAY.value[academicYearId]?.curriculumId ?? NO_CURRICULUM
    return pending !== current
  }

  function setPending(academicYearId: string, value: AcceptableValue) {
    if (typeof value !== 'string') return
    pendingCurriculum.value = {
      ...pendingCurriculum.value,
      [academicYearId]: value,
    }
  }

  function clearPending(academicYearId: string) {
    const next = { ...pendingCurriculum.value }
    delete next[academicYearId]
    pendingCurriculum.value = next
  }

  async function saveCurriculum(academicYearId: string) {
    const target = pendingCurriculum.value[academicYearId]
    if (target === undefined) return

    savingCurriculum.value = {
      ...savingCurriculum.value,
      [academicYearId]: true,
    }
    try {
      if (target === NO_CURRICULUM) {
        const existing = assignmentByAY.value[academicYearId]
        if (existing) {
          await gradeAcademicYearApi.remove(existing.id)
          toast.success('Penetapan kurikulum berhasil dihapus.')
        }
      } else {
        await gradeAcademicYearApi.assign({
          gradeId: gradeId(),
          academicYearId,
          curriculumId: target,
        })
        toast.success('Kurikulum berhasil ditetapkan ke tingkat kelas.')
      }
      clearPending(academicYearId)
      await queryClient.invalidateQueries({
        queryKey: GRADE_ACADEMIC_YEARS_QUERY_KEY,
      })
    } catch (error: unknown) {
      toast.error(
        readServiceError(
          error,
          target === NO_CURRICULUM
            ? 'Gagal menghapus penetapan kurikulum.'
            : 'Gagal menetapkan kurikulum.',
        ),
      )
    } finally {
      savingCurriculum.value = {
        ...savingCurriculum.value,
        [academicYearId]: false,
      }
    }
  }

  return {
    canReadAssignments,
    canUpdateAssignments,
    academicYears: computed(() => yearsQuery.data.value ?? []),
    curricula: computed(() => curriculaQuery.data.value ?? []),
    isLoading: computed(
      () =>
        isEnabled.value &&
        (yearsQuery.isPending.value ||
          curriculaQuery.isPending.value ||
          assignmentsQuery.isPending.value),
    ),
    savingCurriculum,
    currentValue,
    hasPending,
    setPending,
    clearPending,
    saveCurriculum,
  }
}
