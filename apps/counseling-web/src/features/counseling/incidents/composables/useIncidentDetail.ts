import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, toValue } from 'vue'
import type { MaybeRefOrGetter } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { ethicsService } from '@/features/counseling/ethics/services/ethicsService'
import { useSchoolProfileQuery } from '@/features/counseling/references/composables/useCounselingReferences'
import { incidentsService } from '../services/incidentsService'
import type { UpdateIncidentInput, UploadEvidenceInput } from '../types'
import { queryKeys } from '@/shared/queryKeys'

export function useIncidentDetail(incidentId: MaybeRefOrGetter<string>) {
  const queryClient = useQueryClient()
  const resolvedId = computed(() => toValue(incidentId).trim())

  const detailQuery = useQuery({
    queryKey: queryKeys.incident(resolvedId),
    queryFn: () => incidentsService.getById(resolvedId.value),
    enabled: computed(() => resolvedId.value.length > 0),
  })

  const { can } = useRoleGuard()
  const canLoadEthicsRules = computed(
    () => can('counseling-incidents.update') && can('counseling-ethics.read'),
  )

  const schoolProfileQuery = useSchoolProfileQuery()
  const ethicsRulesQuery = useQuery({
    queryKey: queryKeys.ethicsActiveOptions,
    queryFn: () => ethicsService.listActive(),
    enabled: canLoadEthicsRules,
    staleTime: 5 * 60_000,
  })

  async function invalidate() {
    await Promise.all([
      queryClient.invalidateQueries({
        queryKey: queryKeys.incident(resolvedId.value),
      }),
      queryClient.invalidateQueries({
        queryKey: queryKeys.incidents,
      }),
    ])
  }

  const updateMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateIncidentInput }) =>
      incidentsService.update(id, data),
    onSuccess: async () => {
      toast.success('Catatan insiden berhasil diperbarui.')
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memperbarui catatan insiden.'))
    },
  })

  const uploadEvidenceMutation = useMutation({
    mutationFn: (input: UploadEvidenceInput) =>
      incidentsService.uploadEvidence(resolvedId.value, input),
    onSuccess: async () => {
      toast.success('Bukti insiden berhasil diunggah.')
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal mengunggah bukti.'))
    },
  })

  const deleteEvidenceMutation = useMutation({
    mutationFn: (evidenceId: string) =>
      incidentsService.deleteEvidence(resolvedId.value, evidenceId),
    onSuccess: async () => {
      toast.success('Bukti insiden berhasil dihapus.')
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menghapus bukti.'))
    },
  })

  return {
    incident: computed(() => detailQuery.data.value ?? null),
    isPending: detailQuery.isPending,
    isError: detailQuery.isError,
    refetch: detailQuery.refetch,
    schoolProfile: computed(() => schoolProfileQuery.data.value ?? null),
    ethicsRules: computed(() => ethicsRulesQuery.data.value ?? []),
    updateMutation,
    uploadEvidenceMutation,
    deleteEvidenceMutation,
  }
}
