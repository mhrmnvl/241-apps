import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { downloadBlob } from '@mts241alikhlash/web-shared/utils/download'
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { invalidateFinanceLedgerQueries } from '../../shared/invalidate'
import type {
  CreatePaymentPayload,
  StudentPaymentItem,
  VoidPaymentPayload,
} from '../../shared/types'
import { paymentsService } from '../services/paymentsService'

export function usePaymentsMutations() {
  const queryClient = useQueryClient()

  async function invalidateAll() {
    await invalidateFinanceLedgerQueries(queryClient, [
      ['finance', 'payments'],
      ['finance', 'bills'],
    ])
  }

  const createMutation = useMutation({
    mutationFn: async ({
      payload,
      proofFile,
    }: {
      payload: CreatePaymentPayload
      proofFile?: File | null
    }): Promise<{ payment: StudentPaymentItem; proofFailed: boolean }> => {
      const created = await paymentsService.create(payload)
      if (!proofFile) {
        return { payment: created, proofFailed: false }
      }
      try {
        return {
          payment: await paymentsService.uploadProof(created.id, proofFile),
          proofFailed: false,
        }
      } catch (uploadError: unknown) {
        await invalidateAll()
        const detail = readServiceError(
          uploadError,
          'Silakan unggah ulang dari daftar pembayaran.',
        )
        toast.error(
          `Pembayaran ${created.receiptNumber} tercatat, namun bukti gagal diunggah: ${detail}`,
        )
        return { payment: created, proofFailed: true }
      }
    },
    onSuccess: async ({ payment, proofFailed }) => {
      if (proofFailed) return
      toast.success(`Kuitansi ${payment.receiptNumber} berhasil dicatat.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, 'Gagal mencatat pembayaran loket.'),
      )
    },
  })

  const uploadProofMutation = useMutation({
    mutationFn: ({ id, file }: { id: string; file: File }) =>
      paymentsService.uploadProof(id, file),
    onSuccess: async (updated) => {
      toast.success(
        `Bukti pembayaran ${updated.receiptNumber} berhasil diunggah.`,
      )
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal mengunggah berkas bukti.'))
    },
  })

  const voidMutation = useMutation({
    mutationFn: ({
      id,
      payload,
    }: {
      id: string
      payload: VoidPaymentPayload
    }) => paymentsService.void(id, payload),
    onSuccess: async (updated) => {
      toast.success(`Pembayaran ${updated.receiptNumber} telah dibatalkan.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, 'Gagal membatalkan pembayaran loket.'),
      )
    },
  })

  async function downloadProof(payment: StudentPaymentItem): Promise<void> {
    try {
      const blob = await paymentsService.downloadProof(payment.id)
      const fileName =
        payment.proofFile?.originalName ?? `${payment.receiptNumber}.pdf`
      downloadBlob(blob, fileName)
    } catch (error: unknown) {
      toast.error(readServiceError(error, 'Gagal mengunduh berkas bukti.'))
    }
  }

  return {
    createMutation,
    uploadProofMutation,
    voidMutation,
    downloadProof,
  }
}
