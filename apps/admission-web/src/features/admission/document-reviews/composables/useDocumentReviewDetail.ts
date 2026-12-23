import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, ref, type Ref } from 'vue'
import { toast } from 'vue-sonner'
import { admissionKeys } from '../../shared/queryKeys'
import {
  getDocumentReviewDetail,
  saveDocumentDecision,
  sendDocumentReview,
} from '../api/documentReviewApi'
import type { SaveDocumentDecisionStatus } from '../types'

export function useDocumentReviewDetail(applicationId: Ref<string>) {
  const queryClient = useQueryClient()
  const acting = ref(false)

  const detailQuery = useQuery({
    queryKey: computed(() =>
      admissionKeys.documentReviews.detail(applicationId.value),
    ),
    queryFn: () => getDocumentReviewDetail(applicationId.value),
  })

  async function decide(
    documentId: string,
    status: SaveDocumentDecisionStatus,
    note?: string,
  ): Promise<boolean> {
    acting.value = true
    try {
      await saveDocumentDecision(applicationId.value, documentId, {
        status,
        note: note ?? null,
      })
      toast.success(
        status === 'APPROVED'
          ? 'Berkas ditandai disetujui.'
          : 'Berkas ditandai ditolak.',
      )
      await queryClient.invalidateQueries({
        queryKey: admissionKeys.documentReviews.detail(applicationId.value),
      })
      await queryClient.invalidateQueries({
        queryKey: admissionKeys.documentReviews.all,
      })
      return true
    } catch (err: unknown) {
      toast.error(
        readServiceError(err, 'Gagal menyimpan keputusan berkas.'),
      )
      return false
    } finally {
      acting.value = false
    }
  }

  async function send(dataNote?: string): Promise<boolean> {
    acting.value = true
    try {
      const result = await sendDocumentReview(applicationId.value, {
        dataNote: dataNote ?? null,
      })
      toast.success(
        result.outcome === 'REVISION_REQUESTED'
          ? 'Permintaan perbaikan dikirim ke pendaftar.'
          : result.verified
            ? 'Semua berkas disetujui dan pendaftaran terverifikasi.'
            : 'Hasil pemeriksaan berkas dikirim ke pendaftar.',
      )
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: admissionKeys.documentReviews.all,
        }),
        queryClient.invalidateQueries({
          queryKey: admissionKeys.applications.all,
        }),
        queryClient.invalidateQueries({
          queryKey: admissionKeys.decisions.all,
        }),
        queryClient.invalidateQueries({
          queryKey: admissionKeys.stats.all,
        }),
      ])
      return true
    } catch (err: unknown) {
      toast.error(
        readServiceError(err, 'Gagal mengirim hasil pemeriksaan.'),
      )
      await queryClient.invalidateQueries({
        queryKey: admissionKeys.documentReviews.detail(applicationId.value),
      })
      return false
    } finally {
      acting.value = false
    }
  }

  return { detailQuery, acting, decide, send }
}
