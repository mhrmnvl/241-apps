import { computed, toValue } from 'vue'
import type { MaybeRefOrGetter } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { extractCounselingError } from '@/shared/format'
import { casesService } from '../services/casesService'
import type { CreateSessionInput, UpdateSessionInput } from '../types'

export function useCaseSessionsQuery(
  caseId: MaybeRefOrGetter<string>,
  enabled?: MaybeRefOrGetter<boolean>,
) {
  const { hasPermission } = useAuthSession()
  const resolvedId = computed(() => toValue(caseId).trim())
  const canReadSensitive = computed(() =>
    hasPermission('counseling-sessions.read-sensitive'),
  )
  const isEnabled = computed(() => {
    const extra = enabled !== undefined ? Boolean(toValue(enabled)) : true
    return canReadSensitive.value && resolvedId.value.length > 0 && extra
  })

  return useQuery({
    queryKey: ['counseling', 'case-sessions', resolvedId],
    queryFn: () => casesService.listSessions(resolvedId.value),
    enabled: isEnabled,
  })
}

export function useCaseSessionMutations(caseId: MaybeRefOrGetter<string>) {
  const queryClient = useQueryClient()
  const resolvedId = computed(() => toValue(caseId).trim())

  async function invalidate() {
    await Promise.all([
      queryClient.invalidateQueries({
        queryKey: ['counseling', 'case-sessions', resolvedId.value],
      }),
      queryClient.invalidateQueries({
        queryKey: ['counseling', 'case', resolvedId.value],
      }),
      queryClient.invalidateQueries({ queryKey: ['counseling', 'cases'] }),
    ])
  }

  const createMutation = useMutation({
    mutationFn: (payload: CreateSessionInput) =>
      casesService.createSession(resolvedId.value, payload),
    onSuccess: async () => {
      toast.success('Catatan sesi konseling berhasil ditambahkan.')
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(
        extractCounselingError(
          err,
          'Gagal menambahkan catatan sesi konseling.',
        ),
      )
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({
      sessionId,
      data,
    }: {
      sessionId: string
      data: UpdateSessionInput
    }) => casesService.updateSession(resolvedId.value, sessionId, data),
    onSuccess: async () => {
      toast.success('Catatan sesi konseling berhasil diperbarui.')
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(
        extractCounselingError(
          err,
          'Gagal memperbarui catatan sesi konseling.',
        ),
      )
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (sessionId: string) =>
      casesService.deleteSession(resolvedId.value, sessionId),
    onSuccess: async () => {
      toast.success('Catatan sesi konseling berhasil dihapus.')
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(
        extractCounselingError(err, 'Gagal menghapus catatan sesi konseling.'),
      )
    },
  })

  return {
    createMutation,
    updateMutation,
    deleteMutation,
  }
}
