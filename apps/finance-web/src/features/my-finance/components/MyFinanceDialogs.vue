<script setup lang="ts">
import FinanceFilterDialog from '@/features/finance/shared/components/FinanceFilterDialog.vue'
import ReceiptPrintDialog from '@/features/finance/shared/components/ReceiptPrintDialog.vue'
import type {
  DateRangeValue,
  MeBankAccountItem,
  StudentBillItem,
  StudentPaymentItem,
  StudentSavingsTransactionItem,
} from '@/features/finance/shared/types'
import type { CreateMeTransferConfirmationPayload } from '../api/myFinanceApi'
import { myFinanceService } from '../services/myFinanceService'
import MyBillDetailDialog from './MyBillDetailDialog.vue'
import MyBillFilterFields from './MyBillFilterFields.vue'
import MyPaymentFilterFields from './MyPaymentFilterFields.vue'
import MySavingsFilterFields from './MySavingsFilterFields.vue'
import TransferConfirmationDialog from './TransferConfirmationDialog.vue'

defineProps<{
  selectedBill: StudentBillItem | null
  receiptPaymentId: string | null
  bankAccounts: readonly MeBankAccountItem[]
  transferableBills: readonly StudentBillItem[]
  transferSubmitting: boolean
  transferDialogError: string | null
}>()

const billFilterOpen = defineModel<boolean>('billFilterOpen', {
  required: true,
})
const paymentFilterOpen = defineModel<boolean>('paymentFilterOpen', {
  required: true,
})
const savingsFilterOpen = defineModel<boolean>('savingsFilterOpen', {
  required: true,
})
const billDetailOpen = defineModel<boolean>('billDetailOpen', {
  required: true,
})
const receiptOpen = defineModel<boolean>('receiptOpen', { required: true })
const transferDialogOpen = defineModel<boolean>('transferDialogOpen', {
  required: true,
})

const billStatusFilter = defineModel<'ALL' | StudentBillItem['status']>(
  'billStatusFilter',
  { required: true },
)
const billScheduleFilter = defineModel<'ALL' | 'OVERDUE'>(
  'billScheduleFilter',
  { required: true },
)
const paymentStatusFilter = defineModel<'ALL' | StudentPaymentItem['status']>(
  'paymentStatusFilter',
  { required: true },
)
const paymentDateRange = defineModel<DateRangeValue>('paymentDateRange', {
  required: true,
})
const savingsTypeFilter = defineModel<
  'ALL' | StudentSavingsTransactionItem['type']
>('savingsTypeFilter', { required: true })
const savingsStatusFilter = defineModel<
  'ALL' | StudentSavingsTransactionItem['status']
>('savingsStatusFilter', { required: true })
const savingsDateRange = defineModel<DateRangeValue>('savingsDateRange', {
  required: true,
})

const emit = defineEmits<{
  resetBillFilters: []
  resetPaymentFilters: []
  resetSavingsFilters: []
  submitTransferConfirmation: [payload: CreateMeTransferConfirmationPayload]
}>()
</script>

<template>
  <FinanceFilterDialog
    v-model:open="billFilterOpen"
    title="Filter Tagihan Saya"
    description="Saring tagihan berdasarkan status dan jadwal jatuh tempo."
    @reset="emit('resetBillFilters')"
  >
    <MyBillFilterFields
      v-model:status="billStatusFilter"
      v-model:schedule="billScheduleFilter"
    />
  </FinanceFilterDialog>

  <FinanceFilterDialog
    v-model:open="paymentFilterOpen"
    title="Filter Riwayat Pembayaran"
    description="Saring riwayat pembayaran berdasarkan status dan rentang tanggal."
    @reset="emit('resetPaymentFilters')"
  >
    <MyPaymentFilterFields
      v-model:status="paymentStatusFilter"
      v-model:date-range="paymentDateRange"
    />
  </FinanceFilterDialog>

  <FinanceFilterDialog
    v-model:open="savingsFilterOpen"
    title="Filter Mutasi Tabungan"
    description="Saring mutasi tabungan berdasarkan jenis, status, dan rentang tanggal."
    @reset="emit('resetSavingsFilters')"
  >
    <MySavingsFilterFields
      v-model:type="savingsTypeFilter"
      v-model:status="savingsStatusFilter"
      v-model:date-range="savingsDateRange"
    />
  </FinanceFilterDialog>

  <MyBillDetailDialog
    v-model:open="billDetailOpen"
    :bill="selectedBill"
  />

  <ReceiptPrintDialog
    v-model:open="receiptOpen"
    :payment-id="receiptPaymentId"
    :fetch-receipt="myFinanceService.getPaymentReceipt"
    query-key-scope="my-finance"
  />

  <TransferConfirmationDialog
    v-model:open="transferDialogOpen"
    :bank-accounts="bankAccounts"
    :bills="transferableBills"
    :submitting="transferSubmitting"
    :error-message="transferDialogError"
    @submit="emit('submitTransferConfirmation', $event)"
  />
</template>
