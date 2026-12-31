import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import type { Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { gradeApi } from '../api/gradeApi'
import {
  toGradeCreatePayload,
  toGradeUpdatePayload,
} from '../schemas/gradeSchema'
import type { GradeFormValues } from '../schemas/gradeSchema'
import type { Grade } from '../types'

export const GRADES_QUERY_KEY = ['academic', 'grades'] as const
export const GRADE_ACADEMIC_YEARS_QUERY_KEY = [
  'academic',
  'grade-academic-years',
] as const

export function useGrades(search?: Ref<string>) {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()
  const canRead = computed(() => can('classrooms.read'))
  const normalizedSearch = computed(() => search?.value.trim() ?? '')

  const query = useQuery({
    queryKey: computed(() => [...GRADES_QUERY_KEY, normalizedSearch.value]),
    queryFn: () => gradeApi.list(normalizedSearch.value || undefined),
    enabled: canRead,
  })

  function invalidate() {
    void queryClient.invalidateQueries({ queryKey: GRADES_QUERY_KEY })
  }

  const saveMutation = useMutation({
    mutationFn: async ({
      editing,
      values,
    }: {
      editing: Grade | null
      values: GradeFormValues
    }) => {
      if (editing) {
        await gradeApi.update(editing.id, toGradeUpdatePayload(values))
        return
      }
      await gradeApi.create(toGradeCreatePayload(values))
    },
    onSuccess: invalidate,
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => gradeApi.remove(id),
    onSuccess: invalidate,
  })

  async function saveGrade(editing: Grade | null, values: GradeFormValues) {
    await saveMutation.mutateAsync({ editing, values })
    toast.success(
      editing
        ? 'Tingkat kelas berhasil diperbarui.'
        : 'Tingkat kelas berhasil ditambahkan.',
    )
  }

  async function deleteGrade(
    id: string,
    showError = (message: string) => {
      toast.error(message)
    },
  ): Promise<boolean> {
    try {
      await deleteMutation.mutateAsync(id)
      toast.success('Tingkat kelas berhasil dihapus.')
      return true
    } catch (error: unknown) {
      showError(readServiceError(error, 'Gagal menghapus tingkat kelas.'))
      return false
    }
  }

  return {
    grades: computed(() => query.data.value ?? []),
    isLoading: computed(() => query.isPending.value && canRead.value),
    isError: computed(() => query.isError.value),
    isFetching: computed(() => query.isFetching.value),
    isSaving: computed(() => saveMutation.isPending.value),
    refetch: () => query.refetch(),
    saveGrade,
    deleteGrade,
  }
}
