import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, ref, type Ref } from 'vue'
import { toast } from 'vue-sonner'
import { extractAdmissionError } from '@/shared/error'
import { admissionKeys } from '../../shared/queryKeys'
import { listWaves } from '../../waves/api/waveApi'
import {
  acceptDecision,
  acceptManyDecisions,
  cancelAcceptance,
  cancelRejection,
  getDecisionsQueue,
  rejectDecision,
} from '../api/decisionApi'
import type { AcceptManyResponseDto, DecisionQueueQuery } from '../types'

export function useDecisionList(params: Ref<DecisionQueueQuery>) {
  const queryClient = useQueryClient()
  const acting = ref(false)

  const queueQuery = useQuery({
    queryKey: computed(() =>
      admissionKeys.decisions.queue({
        tab: params.value.tab,
        search: params.value.search,
        waveId: params.value.waveId,
        page: params.value.page,
        limit: params.value.limit,
      }),
    ),
    queryFn: () => getDecisionsQueue(params.value),
  })

  const wavesQuery = useQuery({
    queryKey: admissionKeys.waves.list({ limit: 100 }),
    queryFn: () => listWaves({ limit: 100 }),
    staleTime: 60_000,
  })

  const waves = computed(() => wavesQuery.data.value?.data ?? [])

  async function invalidateRelated(): Promise<void> {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: admissionKeys.decisions.all }),
      queryClient.invalidateQueries({
        queryKey: admissionKeys.applications.all,
      }),
      queryClient.invalidateQueries({
        queryKey: admissionKeys.enrollments.all,
      }),
      queryClient.invalidateQueries({ queryKey: admissionKeys.stats.all }),
    ])
  }

  async function runSingle<TResult>(
    task: () => Promise<TResult>,
    successMsg: string,
    fallbackErr: string,
  ): Promise<boolean> {
    acting.value = true
    try {
      await task()
      toast.success(successMsg)
      await invalidateRelated()
      return true
    } catch (err: unknown) {
      toast.error(extractAdmissionError(err, fallbackErr))
      return false
    } finally {
      acting.value = false
    }
  }

  const accept = (id: string, note: string) =>
    runSingle(
      () => acceptDecision(id, { note: note || null }),
      'Pendaftar berhasil diterima.',
      'Gagal menerima pendaftar.',
    )

  const reject = (id: string, reason: string) =>
    runSingle(
      () => rejectDecision(id, { reason }),
      'Pendaftar berhasil ditolak.',
      'Gagal menolak pendaftar.',
    )

  const cancelAccept = (id: string, reason: string) =>
    runSingle(
      () => cancelAcceptance(id, { reason }),
      'Penerimaan berhasil dibatalkan.',
      'Gagal membatalkan penerimaan.',
    )

  const cancelReject = (id: string, reason: string) =>
    runSingle(
      () => cancelRejection(id, { reason }),
      'Penolakan berhasil dibatalkan.',
      'Gagal membatalkan penolakan.',
    )

  async function acceptMany(
    applicationIds: string[],
    note: string,
  ): Promise<AcceptManyResponseDto | null> {
    acting.value = true
    try {
      const response = await acceptManyDecisions({
        applicationIds,
        note: note || null,
      })
      const acceptedCount = response.results.filter(
        (item) => item.outcome === 'ACCEPTED',
      ).length
      toast.success(`${acceptedCount} pendaftar berhasil diterima.`)
      await invalidateRelated()
      return response
    } catch (err: unknown) {
      toast.error(
        extractAdmissionError(err, 'Gagal menerima pendaftar terpilih.'),
      )
      return null
    } finally {
      acting.value = false
    }
  }

  return {
    queueQuery,
    waves,
    acting,
    accept,
    reject,
    acceptMany,
    cancelAccept,
    cancelReject,
  }
}
