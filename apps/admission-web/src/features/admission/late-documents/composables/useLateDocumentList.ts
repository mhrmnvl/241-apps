import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, ref, type Ref } from 'vue'
import { toast } from 'vue-sonner'
import { extractAdmissionError } from '@/shared/error'
import { listDocumentTypes } from '../../document-types/api/documentTypeApi'
import { admissionKeys } from '../../shared/queryKeys'
import { listWaves } from '../../waves/api/waveApi'
import {
  decideLateDocument,
  getLateDocuments,
  uploadLateDocument,
} from '../api/lateDocumentApi'
import type { DecideLateDocumentStatus, LateDocumentQuery } from '../types'

export function useLateDocumentList(params: Ref<LateDocumentQuery>) {
  const queryClient = useQueryClient()
  const acting = ref(false)

  const listQuery = useQuery({
    queryKey: computed(() =>
      admissionKeys.lateDocuments.queue({
        state: params.value.state,
        documentTypeId: params.value.documentTypeId,
        waveId: params.value.waveId,
        search: params.value.search,
        page: params.value.page,
        limit: params.value.limit,
      }),
    ),
    queryFn: () => getLateDocuments(params.value),
  })

  const wavesQuery = useQuery({
    queryKey: admissionKeys.waves.list({ limit: 100 }),
    queryFn: () => listWaves({ limit: 100 }),
    staleTime: 60_000,
  })

  const documentTypesQuery = useQuery({
    queryKey: admissionKeys.documentTypes.all,
    queryFn: () => listDocumentTypes(),
    staleTime: 60_000,
  })

  const lateTypes = computed(() =>
    (documentTypesQuery.data.value ?? []).filter(
      (docType) => docType.requirement === 'LATER',
    ),
  )

  const waves = computed(() => wavesQuery.data.value?.data ?? [])

  async function upload(
    applicationId: string,
    documentTypeId: string,
    file: File,
  ): Promise<boolean> {
    acting.value = true
    try {
      await uploadLateDocument(applicationId, documentTypeId, file)
      toast.success('Berkas susulan berhasil diunggah.')
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: admissionKeys.lateDocuments.all,
        }),
        queryClient.invalidateQueries({
          queryKey: admissionKeys.applications.all,
        }),
      ])
      return true
    } catch (err: unknown) {
      toast.error(extractAdmissionError(err, 'Gagal mengunggah berkas.'))
      return false
    } finally {
      acting.value = false
    }
  }

  async function decide(
    applicationId: string,
    documentId: string,
    status: DecideLateDocumentStatus,
    note?: string,
  ): Promise<boolean> {
    acting.value = true
    try {
      await decideLateDocument(applicationId, documentId, {
        status,
        note: note ?? null,
      })
      toast.success(
        status === 'APPROVED'
          ? 'Berkas susulan disetujui.'
          : 'Berkas susulan ditolak.',
      )
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: admissionKeys.lateDocuments.all,
        }),
        queryClient.invalidateQueries({
          queryKey: admissionKeys.applications.all,
        }),
      ])
      return true
    } catch (err: unknown) {
      toast.error(extractAdmissionError(err, 'Gagal menyimpan keputusan.'))
      return false
    } finally {
      acting.value = false
    }
  }

  return { listQuery, waves, lateTypes, acting, upload, decide }
}
