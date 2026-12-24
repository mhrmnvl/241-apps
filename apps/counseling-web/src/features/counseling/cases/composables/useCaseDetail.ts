import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, toValue } from 'vue'
import type { MaybeRefOrGetter } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useEmployeesQuery } from '@/features/counseling/references/composables/useCounselingReferences'
import { casesService } from '../services/casesService'
import type { SyncCaseIncidentsInput, UpdateCaseInput } from '../types'
import { queryKeys } from '@/shared/queryKeys'

export function useCaseDetail(caseId: MaybeRefOrGetter<string>) {
  const queryClient = useQueryClient()
  const resolvedId = computed(() => toValue(caseId).trim())

  const detailQuery = useQuery({
    queryKey: queryKeys.case(resolvedId),
    queryFn: () => casesService.getById(resolvedId.value),
    enabled: computed(() => resolvedId.value.length > 0),
  })

  const employeesQuery = useEmployeesQuery()

  async function invalidate() {
    await Promise.all([
      queryClient.invalidateQueries({
        queryKey: queryKeys.case(resolvedId.value),
      }),
      queryClient.invalidateQueries({ queryKey: queryKeys.cases }),
    ])
  }

  const updateMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateCaseInput }) =>
      casesService.update(id, data),
    onSuccess: async () => {
      toast.success('Data kasus konseling berhasil diperbarui.')
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal memperbarui kasus konseling.'))
    },
  })

  const syncIncidentsMutation = useMutation({
    mutationFn: (payload: SyncCaseIncidentsInput) =>
      casesService.syncIncidents(resolvedId.value, payload),
    onSuccess: async () => {
      toast.success('Insiden terkait berhasil diperbarui.')
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menyinkronkan insiden kasus.'))
    },
  })

  return {
    caseDetail: computed(() => detailQuery.data.value ?? null),
    isPending: detailQuery.isPending,
    isError: detailQuery.isError,
    refetch: detailQuery.refetch,
    employees: computed(() => employeesQuery.data.value ?? []),
    updateMutation,
    syncIncidentsMutation,
  }
}
