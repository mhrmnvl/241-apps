import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { downloadCsv } from '@mts241alikhlash/web-shared/utils/download'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { ref } from 'vue'
import {
  PAYMENT_METHOD_LABELS,
  PAYMENT_STATUS_LABELS,
} from '../../shared/config'
import type {
  CashAccountItem,
  StudentPaymentItem,
  VoidPaymentPayload,
} from '../../shared/types'
import type { PayerDirectoryEntry } from './usePayments'

export function exportPaymentsToCsv(
  payments: readonly StudentPaymentItem[],
  payerDirectory: ReadonlyMap<string, PayerDirectoryEntry>,
  cashAccountsById: ReadonlyMap<string, CashAccountItem>,
) {
  downloadCsv(
    'pembayaran-loket.csv',
    [
      'No. Kuitansi',
      'Tanggal',
      'Nama Pembayar',
      'Kode',
      'Tingkat / Kelas',
      'Akun Kas',
      'Metode',
      'Total',
      'Status',
      'Catatan',
    ],
    payments.map((row) => {
      const payer = payerDirectory.get(row.payerUserId)
      return [
        row.receiptNumber,
        formatDate(row.paymentDate),
        payer?.name ?? row.payerUserId,
        payer?.code ?? '-',
        payer?.gradeName ?? '-',
        cashAccountsById.get(row.cashAccountId)?.name ?? row.cashAccountId,
        PAYMENT_METHOD_LABELS[row.paymentMethod],
        row.totalAmount,
        PAYMENT_STATUS_LABELS[row.status],
        row.note ?? '',
      ]
    }),
  )
}

export function usePaymentsDialogs(actions: {
  uploadProof: (payload: {
    id: string
    file: File
  }) => Promise<StudentPaymentItem>
  voidPayment: (args: {
    id: string
    payload: VoidPaymentPayload
  }) => Promise<StudentPaymentItem>
}) {
  const filterOpen = ref(false)
  const receiptPaymentId = ref<string | null>(null)
  const receiptOpen = ref(false)
  const uploadTarget = ref<StudentPaymentItem | null>(null)
  const uploadError = ref<string | null>(null)
  const voidTarget = ref<StudentPaymentItem | null>(null)
  const voidError = ref<string | null>(null)

  function openReceiptById(paymentId: string) {
    receiptPaymentId.value = paymentId
    receiptOpen.value = true
  }

  function openReceipt(payment: StudentPaymentItem) {
    openReceiptById(payment.id)
  }

  function openUploadProof(payment: StudentPaymentItem) {
    uploadError.value = null
    uploadTarget.value = payment
  }

  function openVoid(payment: StudentPaymentItem) {
    voidError.value = null
    voidTarget.value = payment
  }

  async function handleUploadProof(payload: { id: string; file: File }) {
    uploadError.value = null
    try {
      await actions.uploadProof(payload)
      uploadTarget.value = null
    } catch (error: unknown) {
      uploadError.value = readServiceError(
        error,
        'Gagal mengunggah berkas bukti pembayaran.',
      )
    }
  }

  async function handleVoid(payload: VoidPaymentPayload) {
    if (!voidTarget.value) return
    voidError.value = null
    try {
      await actions.voidPayment({ id: voidTarget.value.id, payload })
      voidTarget.value = null
    } catch (error: unknown) {
      voidError.value = readServiceError(
        error,
        'Gagal membatalkan pembayaran loket.',
      )
    }
  }

  return {
    filterOpen,
    receiptPaymentId,
    receiptOpen,
    uploadTarget,
    uploadError,
    voidTarget,
    voidError,
    openReceiptById,
    openReceipt,
    openUploadProof,
    openVoid,
    handleUploadProof,
    handleVoid,
  }
}
