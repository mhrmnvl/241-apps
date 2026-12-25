import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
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
        if (values.isActive !== editing.isActive) {
          if (values.isActive) {
            await academicYearApi.activate(editing.id)
          } else {
            await academicYearApi.deactivate(editing.id)
          }
        }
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
    mutationFn: (id: string) => academicYearApi.activate(id),
    onSuccess: invalidate,
  })

  const deactivateMutation = useMutation({
    mutationFn: (id: string) => academicYearApi.deactivate(id),
    onSuccess: invalidate,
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

  async function toggleAcademicYearStatus(
    type: 'activate' | 'deactivate',
    id: string,
  ): Promise<boolean> {
    try {
      if (type === 'activate') {
        await activateMutation.mutateAsync(id)
        toast.success('Tahun ajaran berhasil diaktifkan.')
      } else {
        await deactivateMutation.mutateAsync(id)
        toast.success('Tahun ajaran berhasil dinonaktifkan.')
      }
      return true
    } catch (error: unknown) {
      toast.error(
        readServiceError(
          error,
          type === 'activate'
            ? 'Gagal mengaktifkan tahun ajaran.'
            : 'Gagal menonaktifkan tahun ajaran.',
        ),
      )
      return false
    }
  }

  return {
    academicYears: computed(() => query.data.value ?? []),
    isLoading: computed(() => query.isPending.value && canRead.value),
    isError: computed(() => query.isError.value),
    isFetching: computed(() => query.isFetching.value),
    isSaving: computed(() => saveMutation.isPending.value),
    isToggling: computed(
      () =>
        activateMutation.isPending.value || deactivateMutation.isPending.value,
    ),
    refetch: () => query.refetch(),
    saveAcademicYear,
    deleteAcademicYear,
    toggleAcademicYearStatus,
  }
}
