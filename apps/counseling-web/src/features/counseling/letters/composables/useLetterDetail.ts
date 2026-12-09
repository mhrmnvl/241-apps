import { computed, toValue } from 'vue'
import type { MaybeRefOrGetter } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { extractCounselingError } from '@/shared/format'
import { lettersService } from '../services/lettersService'
import type {
  LinkEvidenceInput,
  UpdateLetterAttachmentInput,
  UploadLetterAttachmentInput,
  VoidLetterInput,
} from '../types'

export function useLetterDetail(letterId: MaybeRefOrGetter<string>) {
  const queryClient = useQueryClient()
  const resolvedId = computed(() => toValue(letterId).trim())

  const detailQuery = useQuery({
    queryKey: ['counseling', 'letter', resolvedId],
    queryFn: () => lettersService.getById(resolvedId.value),
    enabled: computed(() => resolvedId.value.length > 0),
  })

  async function invalidate() {
    await Promise.all([
      queryClient.invalidateQueries({
        queryKey: ['counseling', 'letter', resolvedId.value],
      }),
      queryClient.invalidateQueries({ queryKey: ['counseling', 'letters'] }),
    ])
  }

  const issueMutation = useMutation({
    mutationFn: () => lettersService.issue(resolvedId.value),
    onSuccess: async (issued) => {
      toast.success(
        `Surat diterbitkan dengan nomor ${issued.letterNumber ?? '-'}.`,
      )
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(extractCounselingError(err, 'Gagal menerbitkan surat.'))
    },
  })

  const voidMutation = useMutation({
    mutationFn: (payload: VoidLetterInput) =>
      lettersService.voidLetter(resolvedId.value, payload),
    onSuccess: async () => {
      toast.success('Surat berhasil dibatalkan (VOID).')
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(extractCounselingError(err, 'Gagal membatalkan surat.'))
    },
  })

  const deleteMutation = useMutation({
    mutationFn: () => lettersService.remove(resolvedId.value),
    onSuccess: async () => {
      toast.success('Draf surat berhasil dihapus.')
      await queryClient.invalidateQueries({
        queryKey: ['counseling', 'letters'],
      })
    },
    onError: (err: unknown) => {
      toast.error(extractCounselingError(err, 'Gagal menghapus draf surat.'))
    },
  })

  const uploadArchiveMutation = useMutation({
    mutationFn: (file: File) =>
      lettersService.uploadSignedArchive(resolvedId.value, file),
    onSuccess: async () => {
      toast.success('Scan surat bertanda tangan berhasil diarsipkan.')
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(
        extractCounselingError(err, 'Gagal mengunggah scan bertanda tangan.'),
      )
    },
  })

  const linkEvidenceMutation = useMutation({
    mutationFn: (payload: LinkEvidenceInput) =>
      lettersService.linkEvidence(resolvedId.value, payload),
    onSuccess: async () => {
      toast.success('Bukti insiden berhasil ditautkan ke surat.')
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(extractCounselingError(err, 'Gagal menautkan bukti insiden.'))
    },
  })

  const uploadAttachmentMutation = useMutation({
    mutationFn: (input: UploadLetterAttachmentInput) =>
      lettersService.uploadAttachment(resolvedId.value, input),
    onSuccess: async () => {
      toast.success('Lampiran bukti surat berhasil diunggah.')
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(extractCounselingError(err, 'Gagal mengunggah lampiran.'))
    },
  })

  const updateAttachmentMutation = useMutation({
    mutationFn: ({
      entryId,
      data,
    }: {
      entryId: string
      data: UpdateLetterAttachmentInput
    }) => lettersService.updateAttachment(resolvedId.value, entryId, data),
    onSuccess: async () => {
      toast.success('Pengaturan lampiran diperbarui.')
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(extractCounselingError(err, 'Gagal memperbarui lampiran.'))
    },
  })

  const deleteAttachmentMutation = useMutation({
    mutationFn: (entryId: string) =>
      lettersService.deleteAttachment(resolvedId.value, entryId),
    onSuccess: async () => {
      toast.success('Lampiran surat berhasil dihapus.')
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(extractCounselingError(err, 'Gagal menghapus lampiran.'))
    },
  })

  return {
    letter: computed(() => detailQuery.data.value ?? null),
    isPending: detailQuery.isPending,
    isError: detailQuery.isError,
    refetch: detailQuery.refetch,
    issueMutation,
    voidMutation,
    deleteMutation,
    uploadArchiveMutation,
    linkEvidenceMutation,
    uploadAttachmentMutation,
    updateAttachmentMutation,
    deleteAttachmentMutation,
  }
}
