import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import type { Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { useAcademicYears } from '@/features/academic/academic-year'
import { useGrades } from '@/features/academic/grade'
import { semesterApi } from '@/features/academic/semester'
import { classroomApi } from '../api/classroomApi'
import {
  toClassroomCreatePayload,
  toClassroomUpdatePayload,
} from '../schemas/classroomSchemas'
import type { ClassroomFormValues } from '../schemas/classroomSchemas'
import type { Classroom } from '../types'
import { queryKeys } from '@/shared/queryKeys'

export const CLASSROOMS_QUERY_KEY = ['academic', 'classrooms'] as const

export function useClassrooms(
  academicYearId: Ref<string>,
  search: Ref<string>,
) {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()
  const canRead = computed(() => can('classrooms.read'))
  const canReadSemesters = computed(() => can('semesters.read'))
  const { academicYears } = useAcademicYears()
  const { grades } = useGrades()

  const semestersQuery = useQuery({
    queryKey: queryKeys.semesters,
    queryFn: () => semesterApi.list(),
    enabled: canReadSemesters,
  })

  const query = useQuery({
    queryKey: computed(() => [
      ...CLASSROOMS_QUERY_KEY,
      academicYearId.value || 'all',
      search.value.trim(),
    ]),
    queryFn: () =>
      classroomApi.list({
        academicYearId: academicYearId.value || undefined,
        search: search.value.trim() || undefined,
      }),
    enabled: canRead,
  })

  const activeSemesterId = computed(
    () => findActive(semestersQuery.data.value)?.id ?? '',
  )

  function invalidate() {
    void queryClient.invalidateQueries({ queryKey: CLASSROOMS_QUERY_KEY })
  }

  const saveMutation = useMutation({
    mutationFn: async ({
      editing,
      values,
    }: {
      editing: Classroom | null
      values: ClassroomFormValues
    }) => {
      if (editing) {
        await classroomApi.update(editing.id, toClassroomUpdatePayload(values))
        return
      }
      await classroomApi.create(toClassroomCreatePayload(values))
    },
    onSuccess: invalidate,
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => classroomApi.remove(id),
    onSuccess: invalidate,
  })

  async function saveClassroom(
    editing: Classroom | null,
    values: ClassroomFormValues,
  ) {
    await saveMutation.mutateAsync({ editing, values })
    toast.success(
      editing ? 'Kelas berhasil diperbarui.' : 'Kelas berhasil ditambahkan.',
    )
  }

  async function deleteClassroom(
    id: string,
    showError = (message: string) => {
      toast.error(message)
    },
  ): Promise<boolean> {
    try {
      await deleteMutation.mutateAsync(id)
      toast.success('Kelas berhasil dihapus.')
      return true
    } catch (error: unknown) {
      showError(readServiceError(error, 'Gagal menghapus kelas.'))
      return false
    }
  }

  return {
    classrooms: computed(() => query.data.value ?? []),
    academicYears,
    grades,
    activeSemesterId,
    isLoading: computed(() => query.isPending.value && canRead.value),
    isError: computed(() => query.isError.value),
    isFetching: computed(() => query.isFetching.value),
    isSaving: computed(() => saveMutation.isPending.value),
    refetch: () => query.refetch(),
    saveClassroom,
    deleteClassroom,
  }
}
