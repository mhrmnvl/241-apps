import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { subjectGroupApi } from '../api/subjectGroupApi'
import type { SubjectGroup } from '../types'
import { SUBJECTS_QUERY_KEY } from './useSubjects'

export function useSubjectGroups() {
  const queryClient = useQueryClient()
  const refresh = () =>
    queryClient.invalidateQueries({ queryKey: SUBJECTS_QUERY_KEY })

  const saveMutation = useMutation({
    mutationFn: (input: { editing: SubjectGroup | null; name: string }) =>
      input.editing
        ? subjectGroupApi.rename(input.editing.id, input.name)
        : subjectGroupApi.create(input.name),
    onSuccess: refresh,
  })

  async function saveGroup(editing: SubjectGroup | null, name: string) {
    await saveMutation.mutateAsync({ editing, name })
    toast.success(editing ? 'Nama kelompok diubah.' : 'Kelompok ditambahkan.')
  }

  async function deleteGroup(
    group: SubjectGroup,
    { closeAlert, setLoading }: DeleteActionCallbacks,
  ) {
    setLoading(true)
    try {
      await subjectGroupApi.remove(group.id)
      await refresh()
      toast.success('Kelompok dihapus.')
    } catch (error: unknown) {
      toast.error(readServiceError(error, 'Gagal menghapus kelompok.'))
    } finally {
      setLoading(false)
      closeAlert()
    }
  }

  return { isSavingGroup: saveMutation.isPending, saveGroup, deleteGroup }
}
