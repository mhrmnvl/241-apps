import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { queryKeys } from '@/shared/queryKeys'
import { academicYearApi } from '../api/academicYearApi'
import {
  toAcademicYearCreatePayload,
  toAcademicYearUpdatePayload,
} from '../schemas/academicYearSchema'
import type { AcademicYearFormValues } from '../schemas/academicYearSchema'
import type { AcademicYear } from '../types'

export const ACADEMIC_YEARS_QUERY_KEY = ['academic', 'academic-years'] as const

export function useAcademicYears() {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()
  const canRead = computed(() => can('academic-years.read'))

  const query = useQuery({
    queryKey: ACADEMIC_YEARS_QUERY_KEY,
    queryFn: () => academicYearApi.list(),
    enabled: canRead,
  })

  function invalidate() {
    void queryClient.invalidateQueries({ queryKey: ACADEMIC_YEARS_QUERY_KEY })
  }

  const saveMutation = useMutation({
    mutationFn: async ({
      editing,
      values,
    }: {
      editing: AcademicYear | null
      values: AcademicYearFormValues
    }) => {
      if (editing) {
        await academicYearApi.update(
          editing.id,
          toAcademicYearUpdatePayload(values),
        )
        return
      }
      await academicYearApi.create(toAcademicYearCreatePayload(values))
    },
    onSettled: invalidate,
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => academicYearApi.remove(id),
    onSuccess: invalidate,
  })

  const activateMutation = useMutation({
    mutationFn: ({
      id,
      semesterId,
      previousYearId,
    }: {
      id: string
      semesterId: string
      previousYearId: string | null
    }) => academicYearApi.activate(id, semesterId, previousYearId),
    onSettled: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: ACADEMIC_YEARS_QUERY_KEY }),
        queryClient.invalidateQueries({ queryKey: queryKeys.semesters }),
      ]),
  })

  async function saveAcademicYear(
    editing: AcademicYear | null,
    values: AcademicYearFormValues,
  ) {
    await saveMutation.mutateAsync({ editing, values })
    toast.success(
      editing
        ? 'Tahun ajaran berhasil diperbarui.'
        : 'Tahun ajaran berhasil ditambahkan.',
    )
  }

  async function deleteAcademicYear(id: string): Promise<boolean> {
    try {
      await deleteMutation.mutateAsync(id)
      toast.success('Tahun ajaran berhasil dihapus.')
      return true
    } catch (error: unknown) {
      toast.error(readServiceError(error, 'Gagal menghapus tahun ajaran.'))
      return false
    }
  }

  async function activateAcademicYear(
    id: string,
    semesterId: string,
    previousYearId: string | null,
  ) {
    await activateMutation.mutateAsync({ id, semesterId, previousYearId })
    toast.success('Tahun ajaran dan semester berhasil diaktifkan.')
  }

  return {
    academicYears: computed(() => query.data.value ?? []),
    isLoading: computed(() => query.isPending.value && canRead.value),
    isError: computed(() => query.isError.value),
    isFetching: computed(() => query.isFetching.value),
    isSaving: computed(() => saveMutation.isPending.value),
    isToggling: activateMutation.isPending,
    refetch: () => query.refetch(),
    saveAcademicYear,
    deleteAcademicYear,
    activateAcademicYear,
  }
}
