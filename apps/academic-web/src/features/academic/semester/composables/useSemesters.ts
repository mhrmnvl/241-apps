import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  ACADEMIC_YEARS_QUERY_KEY,
  academicYearApi,
} from '@/features/academic/academic-year'
import { semesterTypeApi } from '@/features/academic/semester-type'
import { semesterApi } from '../api/semesterApi'
import {
  toSemesterCreatePayload,
  toSemesterUpdatePayload,
} from '../schemas/semesterSchema'
import type { SemesterFormValues } from '../schemas/semesterSchema'
import type {
  RolloverSemesterPayload,
  RolloverSummary,
  Semester,
} from '../types'

export const SEMESTERS_QUERY_KEY = ['academic', 'semesters'] as const
export const SEMESTER_TYPES_QUERY_KEY = ['academic', 'semester-types'] as const

export function useSemesters() {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()

  const canReadSemesters = computed(() => can('semesters.read'))
  const canReadAcademicYears = computed(() => can('academic-years.read'))
  const canReadSemesterTypes = computed(() =>
    can('academic-calendar-types.read'),
  )

  const rolloverSummary = ref<RolloverSummary | null>(null)

  const semestersQuery = useQuery({
    queryKey: SEMESTERS_QUERY_KEY,
    queryFn: () => semesterApi.list(),
    enabled: canReadSemesters,
  })

  const academicYearsQuery = useQuery({
    queryKey: ACADEMIC_YEARS_QUERY_KEY,
    queryFn: () => academicYearApi.list(),
    enabled: canReadAcademicYears,
  })

  const semesterTypesQuery = useQuery({
    queryKey: SEMESTER_TYPES_QUERY_KEY,
    queryFn: () => semesterTypeApi.list(),
    enabled: canReadSemesterTypes,
  })

  function invalidateSemesters() {
    return queryClient.invalidateQueries({ queryKey: SEMESTERS_QUERY_KEY })
  }

  const saveMutation = useMutation({
    mutationFn: ({
      editing,
      values,
    }: {
      editing: Semester | null
      values: SemesterFormValues
    }) =>
      editing
        ? semesterApi.update(editing.id, toSemesterUpdatePayload(values))
        : semesterApi.create(toSemesterCreatePayload(values)),
    onSuccess: invalidateSemesters,
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => semesterApi.remove(id),
    onSuccess: invalidateSemesters,
  })

  const activateMutation = useMutation({
    mutationFn: (id: string) => semesterApi.activate(id),
    onSuccess: invalidateSemesters,
  })

  const deactivateMutation = useMutation({
    mutationFn: (id: string) => semesterApi.deactivate(id),
    onSuccess: invalidateSemesters,
  })

  const rolloverMutation = useMutation({
    mutationFn: (payload: RolloverSemesterPayload) =>
      semesterApi.rollover(payload),
    onSuccess: (summary) => {
      rolloverSummary.value = summary
      void invalidateSemesters()
    },
  })

  async function saveSemester(
    editing: Semester | null,
    values: SemesterFormValues,
  ) {
    await saveMutation.mutateAsync({ editing, values })
    toast.success(
      editing
        ? 'Semester berhasil diperbarui.'
        : 'Semester berhasil ditambahkan.',
    )
  }

  async function deleteSemester(id: string): Promise<boolean> {
    try {
      await deleteMutation.mutateAsync(id)
      toast.success('Semester berhasil dihapus.')
      return true
    } catch (error: unknown) {
      toast.error(readServiceError(error, 'Gagal menghapus semester.'))
      return false
    }
  }

  async function toggleSemesterStatus(
    type: 'activate' | 'deactivate',
    id: string,
  ): Promise<Semester[] | null> {
    try {
      if (type === 'activate') {
        await activateMutation.mutateAsync(id)
        toast.success('Semester berhasil diaktifkan.')
      } else {
        await deactivateMutation.mutateAsync(id)
        toast.success('Semester berhasil dinonaktifkan.')
      }
      const fresh = await semestersQuery.refetch()
      return fresh.data ?? semestersQuery.data.value ?? []
    } catch (error: unknown) {
      toast.error(
        readServiceError(
          error,
          type === 'activate'
            ? 'Gagal mengaktifkan semester.'
            : 'Gagal menonaktifkan semester.',
        ),
      )
      return null
    }
  }

  async function rolloverSemester(
    payload: RolloverSemesterPayload,
  ): Promise<boolean> {
    try {
      await rolloverMutation.mutateAsync(payload)
      toast.success('Penyalinan data semester berhasil!')
      return true
    } catch (error: unknown) {
      toast.error(readServiceError(error, 'Gagal menyalin data semester.'))
      return false
    }
  }

  return {
    semesters: computed(() => semestersQuery.data.value ?? []),
    academicYears: computed(() => academicYearsQuery.data.value ?? []),
    semesterTypes: computed(() => semesterTypesQuery.data.value ?? []),
    canReadSemesterTypes,
    isLoading: computed(
      () => semestersQuery.isPending.value && canReadSemesters.value,
    ),
    isError: computed(() => semestersQuery.isError.value),
    isFetching: computed(() => semestersQuery.isFetching.value),
    isSaving: computed(() => saveMutation.isPending.value),
    isToggling: computed(
      () =>
        activateMutation.isPending.value || deactivateMutation.isPending.value,
    ),
    isRollingOver: computed(() => rolloverMutation.isPending.value),
    rolloverSummary,
    clearRolloverSummary: () => {
      rolloverSummary.value = null
    },
    refetch: () => semestersQuery.refetch(),
    saveSemester,
    deleteSemester,
    toggleSemesterStatus,
    rolloverSemester,
  }
}
