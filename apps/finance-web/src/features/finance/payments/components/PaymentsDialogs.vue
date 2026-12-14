<script setup lang="ts">
import FinanceFilterDialog from '../../shared/components/FinanceFilterDialog.vue'
import ReceiptPrintDialog from '../../shared/components/ReceiptPrintDialog.vue'
import VoidReasonDialog from '../../shared/components/VoidReasonDialog.vue'
import type {
  ApplicantRefItem,
  CashAccountItem,
  DateRangeValue,
  GradeRefItem,
  StudentPaymentItem,
  StudentRefItem,
  VoidPaymentPayload,
} from '../../shared/types'
import { paymentsService } from '../services/paymentsService'
import PaymentFilterFields from './PaymentFilterFields.vue'
import PaymentProofUploadDialog from './PaymentProofUploadDialog.vue'

defineProps<{
  cashAccounts: CashAccountItem[]
  grades: GradeRefItem[]
  students: StudentRefItem[]
  applicants: ApplicantRefItem[]
  receiptPaymentId: string | null
  uploadTarget: StudentPaymentItem | null
  uploadSubmitting: boolean
  uploadError: string | null
  voidTarget: StudentPaymentItem | null
  voidSubmitting: boolean
  voidError: string | null
}>()

const emit = defineEmits<{
  resetFilters: []
  closeUpload: []
  submitUpload: [payload: { id: string; file: File }]
  closeVoid: []
  submitVoid: [payload: VoidPaymentPayload]
}>()

const filterOpen = defineModel<boolean>('filterOpen', { required: true })
const receiptOpen = defineModel<boolean>('receiptOpen', { required: true })
const payerFilter = defineModel<string>('payerFilter', { required: true })
const gradeFilter = defineModel<string>('gradeFilter', { required: true })
const cashAccountFilter = defineModel<string>('cashAccountFilter', {
  required: true,
})
const statusFilter = defineModel<'ALL' | StudentPaymentItem['status']>(
  'statusFilter',
  { required: true },
)
const dateRange = defineModel<DateRangeValue>('dateRange', { required: true })
</script>

<template>
  <FinanceFilterDialog
    v-model:open="filterOpen"
    title="Filter Pembayaran Loket"
    description="Saring daftar pembayaran berdasarkan pembayar, akun kas, status, dan rentang tanggal."
    @reset="emit('resetFilters')"
  >
    <PaymentFilterFields
      v-model:payer-user-id="payerFilter"
      v-model:grade-id="gradeFilter"
      v-model:cash-account-id="cashAccountFilter"
      v-model:status="statusFilter"
      v-model:date-range="dateRange"
      :cash-accounts="cashAccounts"
      :grades="grades"
      :students="students"
      :applicants="applicants"
    />
  </FinanceFilterDialog>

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
