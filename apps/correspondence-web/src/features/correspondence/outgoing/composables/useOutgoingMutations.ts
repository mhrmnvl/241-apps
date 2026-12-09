import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { extractCorrespondenceError } from '@/shared/api/errorMessage'
import { outgoingService } from '../services/outgoingService'
import type {
  CreateExternalResult,
  CreateOutgoingLetterPayload,
  ReserveOutgoingLetterPayload,
  VoidOutgoingLetterPayload,
} from '../types'

const ARCHIVE_UPLOAD_FALLBACK =
  'Surat terdaftar, tetapi unggah berkas arsip gagal. Silakan unggah ulang dari aksi baris.'

function toUploadError(error: unknown): Error {
  if (error instanceof Error) return error
  return new Error(extractCorrespondenceError(error, ARCHIVE_UPLOAD_FALLBACK))
}

async function createExternalLetter(input: {
  payload: CreateOutgoingLetterPayload
  archiveFile: File | null
}): Promise<CreateExternalResult> {
  const created = await outgoingService.create(input.payload)
  if (!input.archiveFile) {
    return { letter: created, uploadError: null }
  }
  try {
    const updated = await outgoingService.uploadArchiveFile(
      created.id,
      input.archiveFile,
    )
    return { letter: updated, uploadError: null }
  } catch (error: unknown) {
    return { letter: created, uploadError: toUploadError(error) }
  }
}

export function useOutgoingMutations() {
  const queryClient = useQueryClient()

  function invalidateOutgoing(): void {
    void queryClient.invalidateQueries({
      queryKey: ['correspondence', 'outgoing-letters'],
    })
    void queryClient.invalidateQueries({
      queryKey: ['correspondence', 'dashboard'],
    })
    void queryClient.invalidateQueries({
      queryKey: ['correspondence', 'categories'],
    })
  }

  const reserveMutation = useMutation({
    mutationFn: (payload: ReserveOutgoingLetterPayload) =>
      outgoingService.reserve(payload),
    onSuccess: () => {
      invalidateOutgoing()
      toast.success('Nomor surat berhasil dipesan.')
    },
  })

  const createExternalMutation = useMutation({
    mutationFn: createExternalLetter,
    onSuccess: (result) => {
      invalidateOutgoing()
      if (result.uploadError) {
        toast.error(
          extractCorrespondenceError(
            result.uploadError,
            ARCHIVE_UPLOAD_FALLBACK,
          ),
        )
        return
      }
      toast.success('Arsip surat eksternal berhasil disimpan.')
    },
  })

  const issueMutation = useMutation({
    mutationFn: (id: string) => outgoingService.issue(id),
    onSuccess: () => {
      invalidateOutgoing()
      toast.success('Surat keluar berhasil diterbitkan.')
    },
    onError: (error: unknown) => {
      toast.error(
        extractCorrespondenceError(error, 'Gagal menerbitkan surat keluar.'),
      )
    },
  })

  const voidMutation = useMutation({
    mutationFn: (input: { id: string; payload: VoidOutgoingLetterPayload }) =>
      outgoingService.voidLetter(input.id, input.payload),
    onSuccess: () => {
      invalidateOutgoing()
      toast.success('Surat keluar berhasil dibatalkan.')
    },
  })

  const duplicateMutation = useMutation({
    mutationFn: (id: string) => outgoingService.duplicate(id),
    onSuccess: () => {
      invalidateOutgoing()
      toast.success('Surat berhasil diduplikasi menjadi draf baru.')
    },
    onError: (error: unknown) => {
      toast.error(
        extractCorrespondenceError(error, 'Gagal menduplikasi surat keluar.'),
      )
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => outgoingService.remove(id),
    onSuccess: () => {
      invalidateOutgoing()
      toast.success('Draf surat keluar berhasil dihapus.')
    },
    onError: (error: unknown) => {
      toast.error(
        extractCorrespondenceError(error, 'Gagal menghapus draf surat keluar.'),
      )
    },
  })

  const uploadArchiveMutation = useMutation({
    mutationFn: (input: { id: string; file: File }) =>
      outgoingService.uploadArchiveFile(input.id, input.file),
    onSuccess: () => {
      invalidateOutgoing()
      toast.success('Berkas arsip scan berhasil diunggah.')
    },
  })

  return {
    reserveMutation,
    createExternalMutation,
    issueMutation,
    voidMutation,
    duplicateMutation,
    deleteMutation,
    uploadArchiveMutation,
  }
}
