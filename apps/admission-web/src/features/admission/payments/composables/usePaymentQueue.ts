import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed } from 'vue'
import type { ComputedRef } from 'vue'
import { toast } from 'vue-sonner'
import { admissionKeys } from '../../shared/queryKeys'
import {
  cancelQueuePayment,
  getPaymentQueue,
  verifyQueuePayment,
} from '../api/paymentQueueApi'
import type { PaymentQueueQuery } from '../types'

export function usePaymentQueue(queryParams: ComputedRef<PaymentQueueQuery>) {
  const queryClient = useQueryClient()

  const queueQuery = useQuery({
    queryKey: computed(() =>
      admissionKeys.payments.queue({
        status: queryParams.value.status,
        search: queryParams.value.search,
        waveId: queryParams.value.waveId,
        page: queryParams.value.page,
        limit: queryParams.value.limit,
      }),
    ),
    queryFn: () => getPaymentQueue(queryParams.value),
  })

  async function invalidate(): Promise<void> {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: admissionKeys.payments.all }),
      queryClient.invalidateQueries({
        queryKey: admissionKeys.applications.all,
      }),
      queryClient.invalidateQueries({ queryKey: admissionKeys.stats.all }),
      queryClient.invalidateQueries({
        queryKey: admissionKeys.documentReviews.all,
      }),
      queryClient.invalidateQueries({ queryKey: admissionKeys.decisions.all }),
    ])
  }

  const verifyMutation = useMutation({
    mutationFn: (input: {
      applicationId: string
      status: 'VERIFIED' | 'REJECTED'
      note?: string
    }) => verifyQueuePayment(input.applicationId, input.status, input.note),
    onSuccess: async (_data, input) => {
      await invalidate()
      toast.success(
        input.status === 'VERIFIED'
          ? 'Pembayaran berhasil diverifikasi.'
          : 'Pembayaran ditolak.',
      )
    },
    onError: (err: unknown) => {
      toast.error(
        readServiceError(err, 'Gagal memproses status pembayaran.'),
      )
    },
  })

  const cancelMutation = useMutation({
    mutationFn: (input: { applicationId: string; note: string }) =>
      cancelQueuePayment(input.applicationId, input.note),
    onSuccess: async () => {
      await invalidate()
      toast.success('Verifikasi pembayaran dibatalkan.')
    },
    onError: (err: unknown) => {
      toast.error(
        readServiceError(err, 'Gagal membatalkan verifikasi pembayaran.'),
      )
    },
  })

  return {
    queueQuery,
    acting: computed(
      () => verifyMutation.isPending.value || cancelMutation.isPending.value,
    ),
    verifyPayment: (
      applicationId: string,
      status: 'VERIFIED' | 'REJECTED',
      note?: string,
    ) => verifyMutation.mutateAsync({ applicationId, status, note }),
    cancelPayment: (applicationId: string, note: string) =>
      cancelMutation.mutateAsync({ applicationId, note }),
  }
}
