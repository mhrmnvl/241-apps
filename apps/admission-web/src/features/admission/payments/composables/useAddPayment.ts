import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed } from 'vue'
import type { Ref } from 'vue'
import { toast } from 'vue-sonner'
import { admissionKeys } from '../../shared/queryKeys'
import {
  addStaffPayment,
  getEligibleApplications,
} from '../api/paymentQueueApi'
import type { StaffPaymentPayload } from '../types'

export function useAddPayment(search: Ref<string>, enabled: Ref<boolean>) {
  const queryClient = useQueryClient()

  const eligibleQuery = useQuery({
    queryKey: computed(() =>
      admissionKeys.payments.eligible(search.value.trim()),
    ),
    queryFn: () => getEligibleApplications(search.value.trim() || undefined),
    enabled,
  })

  const submitMutation = useMutation({
    mutationFn: (input: { payload: StaffPaymentPayload; file: File }) =>
      addStaffPayment(input.payload, input.file),
    onSuccess: async () => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: admissionKeys.payments.all }),
        queryClient.invalidateQueries({
          queryKey: admissionKeys.applications.all,
        }),
        queryClient.invalidateQueries({ queryKey: admissionKeys.stats.all }),
        queryClient.invalidateQueries({
          queryKey: admissionKeys.documentReviews.all,
        }),
        queryClient.invalidateQueries({
          queryKey: admissionKeys.decisions.all,
        }),
      ])
      toast.success('Pembayaran berhasil dicatat dan diverifikasi.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal mencatat pembayaran.'))
    },
  })

  return {
    eligibleQuery,
    isSaving: submitMutation.isPending,
    submitPayment: (payload: StaffPaymentPayload, file: File) =>
      submitMutation.mutateAsync({ payload, file }),
  }
}
