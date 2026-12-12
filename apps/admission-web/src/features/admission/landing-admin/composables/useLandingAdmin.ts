import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { extractAdmissionError } from '@/shared/error'
import type { LandingContent, LandingSectionKey } from '../../landing/types'
import { admissionKeys } from '../../shared/queryKeys'
import {
  discardLandingDraft,
  getLandingDraft,
  publishLanding,
  updateLandingSection,
} from '../api/landingAdminApi'

export function useLandingAdmin() {
  const queryClient = useQueryClient()

  const draftQuery = useQuery({
    queryKey: admissionKeys.landingAdmin.draft(),
    queryFn: getLandingDraft,
  })

  const saveMutation = useMutation({
    mutationFn: <K extends LandingSectionKey>(payload: {
      key: K
      content: LandingContent[K]
    }) => updateLandingSection(payload.key, payload.content),
    onSuccess: async () => {
      toast.success('Draf bagian berhasil disimpan.')
      await queryClient.invalidateQueries({
        queryKey: admissionKeys.landingAdmin.draft(),
      })
    },
    onError: (err: unknown) => {
      toast.error(extractAdmissionError(err, 'Gagal menyimpan draf.'))
    },
  })

  const publishMutation = useMutation({
    mutationFn: publishLanding,
    onSuccess: async () => {
      toast.success('Perubahan halaman depan berhasil diterbitkan.')
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: admissionKeys.landingAdmin.draft(),
        }),
        queryClient.invalidateQueries({
          queryKey: admissionKeys.public.publishedLanding(),
        }),
      ])
    },
    onError: (err: unknown) => {
      toast.error(extractAdmissionError(err, 'Gagal menerbitkan perubahan.'))
    },
  })

  const discardMutation = useMutation({
    mutationFn: discardLandingDraft,
    onSuccess: async () => {
      toast.success('Semua perubahan draf telah dibuang.')
      await queryClient.invalidateQueries({
        queryKey: admissionKeys.landingAdmin.draft(),
      })
    },
    onError: (err: unknown) => {
      toast.error(extractAdmissionError(err, 'Gagal membuang perubahan.'))
    },
  })

  return {
    draftQuery,
    saveSection: saveMutation.mutateAsync,
    isSaving: saveMutation.isPending,
    publish: publishMutation.mutateAsync,
    isPublishing: publishMutation.isPending,
    discard: discardMutation.mutateAsync,
    isDiscarding: discardMutation.isPending,
  }
}
