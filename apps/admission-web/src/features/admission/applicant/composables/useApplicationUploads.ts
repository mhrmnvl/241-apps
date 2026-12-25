import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref } from 'vue'
import type { Ref } from 'vue'
import { toast } from 'vue-sonner'
import { MAX_DOCUMENT_BYTES } from '@/shared/format'
import type { PaymentForm, PaymentProofPayload } from '../types'

const ALLOWED_MIME_TYPES = new Set([
  'image/jpeg',
  'image/png',
  'application/pdf',
])

export interface UseApplicationUploadsOptions {
  payment: Ref<PaymentForm>
  uploadDocumentReq: (typeCode: string, file: File) => Promise<void>
  uploadPaymentProofReq: (
    payload: PaymentProofPayload,
    file: File,
  ) => Promise<void>
  refresh: () => Promise<void>
}

export function useApplicationUploads(options: UseApplicationUploadsOptions) {
  const documentFiles = ref<Record<string, File | null>>({})
  const uploadingDoc = ref<string | null>(null)
  const paymentFile = ref<File | null>(null)
  const uploadingPayment = ref(false)

  function onDocumentFileChange(typeCode: string, event: Event): void {
    if (uploadingDoc.value) return
    const input = event.target as HTMLInputElement
    const selected = input.files?.[0] ?? null
    if (selected && !ALLOWED_MIME_TYPES.has(selected.type)) {
      toast.error('Format berkas harus JPG, PNG, atau PDF.')
      input.value = ''
      documentFiles.value[typeCode] = null
      return
    }
    if (selected && selected.size > MAX_DOCUMENT_BYTES) {
      toast.error('Ukuran berkas melebihi batas maksimal 10 MB.')
      input.value = ''
      documentFiles.value[typeCode] = null
      return
    }
    documentFiles.value[typeCode] = selected
  }

  function clearDocumentFile(typeCode: string): void {
    documentFiles.value[typeCode] = null
  }

  async function uploadDocument(typeCode: string): Promise<boolean> {
    if (uploadingDoc.value) return false
    const file = documentFiles.value[typeCode]
    if (!file) {
      toast.error('Pilih berkas terlebih dahulu.')
      return false
    }
    if (file.size > MAX_DOCUMENT_BYTES) {
      toast.error('Ukuran berkas melebihi batas maksimal 10 MB.')
      return false
    }
    uploadingDoc.value = typeCode
    try {
      await options.uploadDocumentReq(typeCode, file)
      await options.refresh()
      documentFiles.value[typeCode] = null
      toast.success('Berkas berhasil diunggah.')
      return true
    } catch (err: unknown) {
      toast.error(readServiceError(err, 'Gagal mengunggah berkas.'))
      return false
    } finally {
      uploadingDoc.value = null
    }
  }

  function onPaymentFileChange(event: Event): void {
    const input = event.target as HTMLInputElement
    const selected = input.files?.[0] ?? null
    if (selected && !ALLOWED_MIME_TYPES.has(selected.type)) {
      toast.error('Format berkas harus JPG, PNG, atau PDF.')
      input.value = ''
      paymentFile.value = null
      return
    }
    if (selected && selected.size > MAX_DOCUMENT_BYTES) {
      toast.error('Ukuran berkas melebihi batas maksimal 10 MB.')
      input.value = ''
      paymentFile.value = null
      return
    }
    paymentFile.value = selected
  }

  async function uploadPayment(): Promise<void> {
    if (uploadingPayment.value) return
    if (!paymentFile.value) {
      toast.error('Pilih berkas bukti transfer.')
      return
    }
    if (paymentFile.value.size > MAX_DOCUMENT_BYTES) {
      toast.error('Ukuran berkas melebihi batas maksimal 10 MB.')
      return
    }
    uploadingPayment.value = true
    try {
      await options.uploadPaymentProofReq(
        {
          bankName: options.payment.value.bankName,
          bankAccountId: options.payment.value.bankAccountId,
          senderAccountName: options.payment.value.senderAccountName,
          transferDate: options.payment.value.transferDate,
        },
        paymentFile.value,
      )
      await options.refresh()
      paymentFile.value = null
      toast.success('Bukti pembayaran berhasil diunggah.')
    } catch (err: unknown) {
      toast.error(readServiceError(err, 'Gagal mengunggah bukti pembayaran.'))
    } finally {
      uploadingPayment.value = false
    }
  }

  return {
    documentFiles,
    uploadingDoc,
    onDocumentFileChange,
    clearDocumentFile,
    uploadDocument,
    paymentFile,
    uploadingPayment,
    onPaymentFileChange,
    uploadPayment,
  }
}
