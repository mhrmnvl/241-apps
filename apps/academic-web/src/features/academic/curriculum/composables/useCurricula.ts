import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import type { Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { useAcademicYears } from '@/features/academic/academic-year'
import { curriculumApi } from '../api/curriculumApi'
import {
  toCurriculumCreatePayload,
  toCurriculumUpdatePayload,
} from '../schemas/curriculumSchema'
import type { CurriculumFormValues } from '../schemas/curriculumSchema'
import type { Curriculum } from '../types'

export const CURRICULA_QUERY_KEY = ['academic', 'curricula'] as const

export function useCurricula(academicYearId: Ref<string>) {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()
  const canRead = computed(() => can('curricula.read'))
  const { academicYears } = useAcademicYears()

  const query = useQuery({
    queryKey: computed(() => [
      ...CURRICULA_QUERY_KEY,
      academicYearId.value || 'all',
    ]),
    queryFn: () => curriculumApi.list(academicYearId.value || undefined),
    enabled: canRead,
  })

  function invalidate() {
    void queryClient.invalidateQueries({ queryKey: CURRICULA_QUERY_KEY })
  }

  const saveMutation = useMutation({
    mutationFn: async ({
      editing,
      values,
    }: {
      editing: Curriculum | null
      values: CurriculumFormValues
    }) => {
      if (editing) {
        await curriculumApi.update(
          editing.id,
          toCurriculumUpdatePayload(values),
        )
        return
      }
      await curriculumApi.create(toCurriculumCreatePayload(values))
    },
    onSuccess: invalidate,
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => curriculumApi.remove(id),
    onSuccess: invalidate,
  })

  async function saveCurriculum(
    editing: Curriculum | null,
    values: CurriculumFormValues,
  ) {
    await saveMutation.mutateAsync({ editing, values })
    toast.success(
      editing
        ? 'Kurikulum berhasil diperbarui.'
        : 'Kurikulum berhasil ditambahkan.',
    )
  }

  async function deleteCurriculum(
    id: string,
    showError = (message: string) => {
      toast.error(message)
    },
  ): Promise<boolean> {
    try {
      await deleteMutation.mutateAsync(id)
      toast.success('Kurikulum berhasil dihapus.')
      return true
    } catch (error: unknown) {
      showError(readServiceError(error, 'Gagal menghapus kurikulum.'))
      return false
    }
  }

  return {
    curricula: computed(() => query.data.value ?? []),
    academicYears,
    isLoading: computed(() => query.isPending.value && canRead.value),
    isError: computed(() => query.isError.value),
    isFetching: computed(() => query.isFetching.value),
    isSaving: computed(() => saveMutation.isPending.value),
    refetch: () => query.refetch(),
    saveCurriculum,
    deleteCurriculum,
  }
}
