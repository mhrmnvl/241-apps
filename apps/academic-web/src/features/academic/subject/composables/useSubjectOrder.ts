import { computed, shallowRef, type Ref } from 'vue'
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { subjectGroupApi } from '../api/subjectGroupApi'
import {
  moveSubjectRow,
  toSubjectOrder,
  type MoveDirection,
  type SubjectBlock,
} from '../services/subjectBlocks'
import { SUBJECTS_QUERY_KEY } from './useSubjects'

export function useSubjectOrder(saved: Ref<SubjectBlock[]>) {
  const queryClient = useQueryClient()
  const draft = shallowRef<SubjectBlock[] | null>(null)

  const saveMutation = useMutation({
    mutationFn: async (blocks: SubjectBlock[]) => {
      await subjectGroupApi.saveOrder(toSubjectOrder(blocks))
      await queryClient.invalidateQueries({ queryKey: SUBJECTS_QUERY_KEY })
    },
    onSuccess: () => {
      draft.value = null
      toast.success('Urutan mata pelajaran tersimpan.')
    },
    onError: (error) => {
      toast.error(readServiceError(error, 'Gagal menyimpan urutan.'))
    },
  })

  return {
    draft,
    hasChanges: computed(
      () => draft.value !== null && draft.value !== saved.value,
    ),
    isSaving: saveMutation.isPending,
    start: () => {
      draft.value = saved.value
    },
    cancel: () => {
      draft.value = null
    },
    move: (key: string, direction: MoveDirection) => {
      if (!draft.value) return
      draft.value = moveSubjectRow(draft.value, key, direction)
    },
    save: () => {
      if (draft.value) saveMutation.mutate(draft.value)
    },
  }
}
