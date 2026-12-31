import { computed, shallowRef, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { z } from 'zod'
import {
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { notifyAssessmentError } from '@/shared/api/errorMessage'
import { emptyTeachingAssignmentApi } from '../api/emptyTeachingAssignmentApi'
import { teachingQueryKeys } from '../queryKeys'
import type { EmptyTeachingAssignment } from '../types'

export function useEmptyTeachingAssignments() {
  const client = useQueryClient()
  const semester = useQueryState('semesterId', queryString())
  const uuid = z.guid()
  const query = useQuery({
    queryKey: computed(() =>
      teachingQueryKeys.empty(uuid.safeParse(semester.value).data ?? null),
    ),
    queryFn: ({ queryKey, signal }) =>
      emptyTeachingAssignmentApi.list(queryKey[3], signal),
  })
  const semesterId = computed({
    get: () => query.data.value?.semesterId ?? '',
    set: (value: string) => {
      semester.value = value
    },
  })
  const options = computed(
    () =>
      query.data.value?.semesters.map(({ id, name }) => ({
        value: id,
        label: name,
      })) ?? [],
  )
  const selected = shallowRef<EmptyTeachingAssignment | null>(null)
  watch(semesterId, () => {
    selected.value = null
  })

  const removal = useMutation({
    mutationFn: ({
      row,
      semester,
    }: {
      row: EmptyTeachingAssignment
      semester: string
    }) => emptyTeachingAssignmentApi.delete(row.id, semester, row.version),
    onSuccess: () => {
      toast.success('Penugasan dihapus.')
    },
    onError: (error) => {
      notifyAssessmentError(error, 'Penugasan belum bisa dihapus.')
    },
    onSettled: async () => {
      selected.value = null
      await client.invalidateQueries({ queryKey: teachingQueryKeys.all })
    },
  })

  function confirm() {
    if (!selected.value || removal.isPending.value) return
    removal.mutate({ row: selected.value, semester: semesterId.value })
  }

  return {
    query,
    semesterId,
    options,
    selected,
    busy: removal.isPending,
    confirm,
  }
}
