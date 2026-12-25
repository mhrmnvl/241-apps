import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import type { Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { subjectApi } from '../api/subjectApi'
import {
  toSubjectCreatePayload,
  toSubjectUpdatePayload,
} from '../schemas/subjectSchema'
import type { SubjectFormValues } from '../schemas/subjectSchema'
import type { Subject } from '../types'

export const SUBJECTS_QUERY_KEY = ['academic', 'subjects'] as const

export function useSubjects(search?: Ref<string>) {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()
  const canRead = computed(() => can('subjects.read'))
  const normalizedSearch = computed(() => search?.value.trim() ?? '')

  const query = useQuery({
    queryKey: computed(() => [...SUBJECTS_QUERY_KEY, normalizedSearch.value]),
    queryFn: () => subjectApi.list(normalizedSearch.value || undefined),
    enabled: canRead,
  })

  function invalidate() {
    void queryClient.invalidateQueries({ queryKey: SUBJECTS_QUERY_KEY })
  }

  const saveMutation = useMutation({
    mutationFn: async ({
      editing,
      values,
    }: {
      editing: Subject | null
      values: SubjectFormValues
    }) => {
      if (editing) {
        await subjectApi.update(editing.id, toSubjectUpdatePayload(values))
        return
      }
      await subjectApi.create(toSubjectCreatePayload(values))
    },
    onSuccess: invalidate,
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => subjectApi.remove(id),
    onSuccess: invalidate,
  })

  async function saveSubject(
    editing: Subject | null,
    values: SubjectFormValues,
  ) {
    await saveMutation.mutateAsync({ editing, values })
    toast.success(
      editing
        ? 'Berhasil memperbarui mata pelajaran.'
        : 'Berhasil menambah mata pelajaran.',
    )
  }

  async function deleteSubject(id: string): Promise<boolean> {
    try {
      await deleteMutation.mutateAsync(id)
      toast.success('Mata pelajaran berhasil dihapus.')
      return true
    } catch (error: unknown) {
      toast.error(readServiceError(error, 'Gagal menghapus mata pelajaran.'))
      return false
    }
  }

  return {
    subjects: computed(() => query.data.value ?? []),
    isLoading: computed(() => query.isPending.value && canRead.value),
    isError: computed(() => query.isError.value),
    isFetching: computed(() => query.isFetching.value),
    isSaving: computed(() => saveMutation.isPending.value),
    refetch: () => query.refetch(),
    saveSubject,
    deleteSubject,
  }
}
