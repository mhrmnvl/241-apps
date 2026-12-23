import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed } from 'vue'
import { toast } from 'vue-sonner'
import { admissionKeys } from '../../shared/queryKeys'
import {
  getApplicantAnnouncements,
  getMyApplication,
  getMyNotifications,
  markAllNotificationsRead,
  submitMyApplication,
  updateMyApplication,
  uploadMyAttachment,
  uploadMyDocument,
  uploadMyPaymentProof,
} from '../api/myApplicationApi'
import type {
  ApplicationFormSource,
  PaymentProofPayload,
  UpdateMyApplicationRequest,
} from '../types'

export function isNotFoundError(err: unknown): boolean {
  return err instanceof ServiceRequestError && err.response.status === 404
}

export function useMyApplicationDashboard() {
  const queryClient = useQueryClient()

  const applicationQuery = useQuery({
    queryKey: admissionKeys.applicant.myApplication(),
    queryFn: getMyApplication,
    retry: false,
  })

  const hasApplication = computed(() => Boolean(applicationQuery.data.value))

  const notificationsQuery = useQuery({
    queryKey: admissionKeys.applicant.notifications(),
    queryFn: getMyNotifications,
    enabled: hasApplication,
    retry: false,
  })

  const announcementsQuery = useQuery({
    queryKey: admissionKeys.public.publishedAnnouncements(),
    queryFn: getApplicantAnnouncements,
    enabled: hasApplication,
    retry: false,
  })

  const markReadMutation = useMutation({
    mutationFn: markAllNotificationsRead,
    onSuccess: () => {
      void queryClient.invalidateQueries({
        queryKey: admissionKeys.applicant.notifications(),
      })
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menandai notifikasi.'))
    },
  })

  async function refetchAll(): Promise<void> {
    await applicationQuery.refetch()
    if (applicationQuery.data.value) {
      await Promise.all([
        notificationsQuery.refetch(),
        announcementsQuery.refetch(),
      ])
    }
  }

  return {
    applicationQuery,
    notificationsQuery,
    announcementsQuery,
    markAllRead: () => markReadMutation.mutateAsync(),
    isMarkingRead: markReadMutation.isPending,
    refetchAll,
  }
}

export function createApplicantFormSource(
  invalidate: () => Promise<void>,
): ApplicationFormSource {
  return {
    fetchApplication: async () => getMyApplication(),
    updateStep: async (payload: UpdateMyApplicationRequest) => {
      const updated = await updateMyApplication(payload)
      await invalidate()
      return updated
    },
    uploadAttachment: async (file: File) => {
      const uploaded = await uploadMyAttachment(file)
      return { id: uploaded.id }
    },
    uploadDocument: async (typeCode: string, file: File) => {
      await uploadMyDocument(typeCode, file)
      await invalidate()
    },
    uploadPaymentProof: async (payload: PaymentProofPayload, file: File) => {
      await uploadMyPaymentProof(payload, file)
      await invalidate()
    },
    submit: async () => {
      await submitMyApplication()
      await invalidate()
    },
  }
}
