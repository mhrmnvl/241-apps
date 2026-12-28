<script setup lang="ts">
import ReceiptPrintDialog from '../../shared/components/ReceiptPrintDialog.vue'
import VoidReasonDialog from '../../shared/components/VoidReasonDialog.vue'
import type { StudentPaymentItem, VoidPaymentPayload } from '../../shared/types'
import { paymentsService } from '../services/paymentsService'
import PaymentProofUploadDialog from './PaymentProofUploadDialog.vue'

defineProps<{
  receiptPaymentId: string | null
  uploadTarget: StudentPaymentItem | null
  uploadSubmitting: boolean
  uploadError: string | null
  voidTarget: StudentPaymentItem | null
  voidSubmitting: boolean
  voidError: string | null
}>()

const emit = defineEmits<{
  closeUpload: []
  submitUpload: [payload: { id: string; file: File }]
  closeVoid: []
  submitVoid: [payload: VoidPaymentPayload]
}>()

const receiptOpen = defineModel<boolean>('receiptOpen', { required: true })
</script>

<template>
  <ReceiptPrintDialog
    v-model:open="receiptOpen"
    :payment-id="receiptPaymentId"
    :fetch-receipt="paymentsService.getReceipt"
    query-key-scope="payments"
  />

  <PaymentProofUploadDialog
    :open="uploadTarget !== null"
    :payment="uploadTarget"
    :submitting="uploadSubmitting"
    :error-message="uploadError"
    @update:open="(val) => val || emit('closeUpload')"
    @submit="emit('submitUpload', $event)"
  />

  <VoidReasonDialog
    :open="voidTarget !== null"
    title="Batalkan Pembayaran Loket"
    confirm-label="Batalkan Pembayaran"
    :document-number="voidTarget?.receiptNumber"
    :submitting="voidSubmitting"
    :error-message="voidError"
    @update:open="(val) => val || emit('closeVoid')"
    @submit="emit('submitVoid', $event)"
  />
</template>
