import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed } from 'vue'
import type { ComputedRef } from 'vue'
import { toast } from 'vue-sonner'
import { admissionKeys } from '../../shared/queryKeys'
import {
  acceptApplication,
  enrollApplication,
  getApplicationDetail,
  rejectApplication,
  requestApplicationRevision,
  verifyApplication,
  verifyApplicationDocument,
  verifyApplicationPayment,
} from '../api/applicationAdminApi'
import type { EnrollApplicantRequest } from '../types'

export function useApplicationDetail(applicationId: ComputedRef<string>) {
  const queryClient = useQueryClient()

  const detailQuery = useQuery({
    queryKey: computed(() =>
      admissionKeys.applications.detail(applicationId.value),
    ),
    queryFn: () => getApplicationDetail(applicationId.value),
    enabled: computed(() => Boolean(applicationId.value)),
  })

  async function invalidate(): Promise<void> {
    await Promise.all([
      queryClient.invalidateQueries({
        queryKey: admissionKeys.applications.all,
      }),
      queryClient.invalidateQueries({ queryKey: admissionKeys.stats.all }),
      queryClient.invalidateQueries({ queryKey: admissionKeys.payments.all }),
      queryClient.invalidateQueries({
        queryKey: admissionKeys.documentReviews.all,
      }),
      queryClient.invalidateQueries({ queryKey: admissionKeys.decisions.all }),
      queryClient.invalidateQueries({
        queryKey: admissionKeys.enrollments.all,
      }),
    ])
  }

  function makeAction<TInput, TResult>(
    fn: (input: TInput) => Promise<TResult>,
    successMsg: string,
    errorMsg: string,
  ) {
    return useMutation({
      mutationFn: fn,
      onSuccess: async () => {
        await invalidate()
        toast.success(successMsg)
      },
      onError: (err: unknown) => {
        toast.error(readServiceError(err, errorMsg))
      },
    })
  }

  const verifyDoc = makeAction(
    (input: {
      docId: string
      status: 'APPROVED' | 'REJECTED'
      note?: string
    }) =>
      verifyApplicationDocument(
        applicationId.value,
        input.docId,
        input.status,
        input.note,
      ),
    'Status berkas berhasil diperbarui.',
    'Gagal memperbarui status berkas.',
  )

  const verifyPay = makeAction(
    (input: { status: 'VERIFIED' | 'REJECTED'; note?: string }) =>
      verifyApplicationPayment(applicationId.value, input.status, input.note),
    'Status pembayaran berhasil diperbarui.',
    'Gagal memperbarui status pembayaran.',
  )

  const revise = makeAction(
    (note: string) => requestApplicationRevision(applicationId.value, note),
    'Permintaan revisi berhasil dikirim.',
    'Gagal mengirim permintaan revisi.',
  )

  const verifyApp = makeAction(
    () => verifyApplication(applicationId.value),
    'Pendaftaran berhasil diverifikasi.',
    'Gagal memverifikasi pendaftaran.',
  )

  const acceptApp = makeAction(
    (note?: string) => acceptApplication(applicationId.value, note),
    'Pendaftar berhasil diterima.',
    'Gagal menerima pendaftar.',
  )

  const rejectApp = makeAction(
    (reason: string) => rejectApplication(applicationId.value, reason),
    'Pendaftar berhasil ditolak.',
    'Gagal menolak pendaftar.',
  )

  const enrollApp = makeAction(
    (body: EnrollApplicantRequest) =>
      enrollApplication(applicationId.value, body),
    'Pendaftar berhasil didaftarkan sebagai santri.',
    'Gagal memproses daftar ulang.',
  )

  const acting = computed(
    () =>
      verifyDoc.isPending.value ||
      verifyPay.isPending.value ||
      revise.isPending.value ||
      verifyApp.isPending.value ||
      acceptApp.isPending.value ||
      rejectApp.isPending.value ||
      enrollApp.isPending.value,
  )

  return {
    detailQuery,
    acting,
    verifyDoc: (
      docId: string,
      status: 'APPROVED' | 'REJECTED',
      note?: string,
    ) => verifyDoc.mutateAsync({ docId, status, note }),
    verifyPayment: (status: 'VERIFIED' | 'REJECTED', note?: string) =>
      verifyPay.mutateAsync({ status, note }),
    requestRevision: (note: string) => revise.mutateAsync(note),
    verifyApplication: () => verifyApp.mutateAsync(),
    accept: (note?: string) => acceptApp.mutateAsync(note),
    reject: (reason: string) => rejectApp.mutateAsync(reason),
    enroll: (body: EnrollApplicantRequest) => enrollApp.mutateAsync(body),
  }
}
