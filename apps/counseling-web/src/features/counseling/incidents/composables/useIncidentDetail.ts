import { computed, toValue } from 'vue'
import type { MaybeRefOrGetter } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { ethicsService } from '@/features/counseling/ethics/services/ethicsService'
import { useSchoolProfileQuery } from '@/features/counseling/references/composables/useCounselingReferences'
import { extractCounselingError } from '@/shared/format'
import { incidentsService } from '../services/incidentsService'
import type { UpdateIncidentInput, UploadEvidenceInput } from '../types'

export function useIncidentDetail(incidentId: MaybeRefOrGetter<string>) {
  const queryClient = useQueryClient()
  const resolvedId = computed(() => toValue(incidentId).trim())

  const detailQuery = useQuery({
    queryKey: ['counseling', 'incident', resolvedId],
    queryFn: () => incidentsService.getById(resolvedId.value),
    enabled: computed(() => resolvedId.value.length > 0),
  })

  const { hasPermission } = useAuthSession()
  const canLoadEthicsRules = computed(
    () =>
      hasPermission('counseling-incidents.update') &&
      hasPermission('counseling-ethics.read'),
  )

  const schoolProfileQuery = useSchoolProfileQuery()
  const ethicsRulesQuery = useQuery({
    queryKey: ['counseling', 'ethics', 'active-options'],
    queryFn: () => ethicsService.list({ isActive: true, limit: 100 }),
    enabled: canLoadEthicsRules,
    staleTime: 5 * 60_000,
  })

  async function invalidate() {
    await Promise.all([
      queryClient.invalidateQueries({
        queryKey: ['counseling', 'incident', resolvedId.value],
      }),
      queryClient.invalidateQueries({
        queryKey: ['counseling', 'incidents'],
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
      toast.error(
        extractCounselingError(error, 'Gagal memperbarui catatan insiden.'),
      )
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
      toast.error(extractCounselingError(error, 'Gagal mengunggah bukti.'))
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
      toast.error(extractCounselingError(error, 'Gagal menghapus bukti.'))
    },
  })

  return {
    incident: computed(() => detailQuery.data.value ?? null),
    isPending: detailQuery.isPending,
    isError: detailQuery.isError,
    refetch: detailQuery.refetch,
    schoolProfile: computed(() => schoolProfileQuery.data.value ?? null),
    ethicsRules: computed(() => ethicsRulesQuery.data.value?.data ?? []),
    updateMutation,
    uploadEvidenceMutation,
    deleteEvidenceMutation,
  }
}
