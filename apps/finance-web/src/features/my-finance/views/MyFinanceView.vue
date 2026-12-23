<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, provide, ref } from 'vue'
import { toast } from 'vue-sonner'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type {
  StudentBillItem,
  StudentPaymentItem,
} from '@/features/finance/shared/types'
import type { CreateMeTransferConfirmationPayload } from '../api/myFinanceApi'
import { createMyBillColumns } from '../components/myBillColumns'
import { createMyPaymentColumns } from '../components/myPaymentColumns'
import { createMySavingsColumns } from '../components/mySavingsColumns'
import MyFinanceAlerts from '../components/MyFinanceAlerts.vue'
import MyFinanceDialogs from '../components/MyFinanceDialogs.vue'
import MyFinanceSummaryCards from '../components/MyFinanceSummaryCards.vue'
import MyFinanceTabs from '../components/MyFinanceTabs.vue'
import { MY_FINANCE_KEY, useMyFinance } from '../composables/useMyFinance'

const state = useMyFinance()
provide(MY_FINANCE_KEY, state)

const billFilterOpen = ref(false)
const paymentFilterOpen = ref(false)
const savingsFilterOpen = ref(false)
const selectedBill = ref<StudentBillItem | null>(null)
const billDetailOpen = ref(false)
const receiptPaymentId = ref<string | null>(null)
const receiptOpen = ref(false)
const transferDialogError = ref<string | null>(null)

function openTransferDialog() {
  transferDialogError.value = null
  state.transferDialogOpen.value = true
}

async function handleSubmitTransferConfirmation(
  payload: CreateMeTransferConfirmationPayload,
) {
  transferDialogError.value = null
  try {
    await state.createTransferConfirmationMutation.mutateAsync(payload)
    state.transferDialogOpen.value = false
  } catch (error: unknown) {
    transferDialogError.value = readServiceError(
      error,
      'Gagal mengirim konfirmasi transfer.',
    )
  }
}

async function copyAccountNumber(accountNumber: string) {
  try {
    await navigator.clipboard.writeText(accountNumber)
    toast.success('Nomor rekening berhasil disalin.')
  } catch {
    toast.error('Gagal menyalin nomor rekening.')
  }
}

function openBillDetail(bill: StudentBillItem) {
  selectedBill.value = bill
  billDetailOpen.value = true
}

function openReceipt(payment: StudentPaymentItem) {
  receiptPaymentId.value = payment.id
  receiptOpen.value = true
}

const billColumns = computed(() =>
  createMyBillColumns({ onView: openBillDetail }),
)
const paymentColumns = computed(() =>
  createMyPaymentColumns({ onPrintReceipt: openReceipt }),
)
const savingsColumns = computed(() => createMySavingsColumns())
</script>

<template>
  <div
    class="flex min-h-0 flex-1 flex-col"
    data-testid="my-finance-view"
  >
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Keuangan Saya</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <MyFinanceAlerts
          :can-read-bills="state.canReadBills.value"
          :can-read-savings="state.canReadSavings.value"
          :summary-error="state.summaryError.value"
          :savings-error="state.savingsError.value"
          @refetch-summary="() => void state.refetchSummary()"
          @refetch-savings="() => void state.refetchSavings()"
        />

        <MyFinanceSummaryCards
          :can-read-bills="state.canReadBills.value"
          :can-read-savings="state.canReadSavings.value"
          :summary="state.summary.value"
          :summary-pending="state.summaryPending.value"
          :summary-error="state.summaryError.value"
          :savings-balance="state.savingsBalance.value"
          :savings-pending="state.savingsPending.value"
          :savings-error="state.savingsError.value"
        />

        <Alert
          v-if="!state.canReadBills.value && !state.canReadSavings.value"
          class="shrink-0"
          data-testid="my-finance-no-access-alert"
        >
          <AlertTitle>Akses keuangan pribadi tidak tersedia</AlertTitle>
          <AlertDescription>
            Anda belum memiliki izin untuk melihat tagihan maupun tabungan
            pribadi.
          </AlertDescription>
        </Alert>

        <MyFinanceTabs
          v-if="state.canReadBills.value || state.canReadSavings.value"
          :bill-columns="billColumns"
          :payment-columns="paymentColumns"
          :savings-columns="savingsColumns"
          @open-bill-filter="billFilterOpen = true"
          @open-payment-filter="paymentFilterOpen = true"
          @open-savings-filter="savingsFilterOpen = true"
          @open-bill-detail="openBillDetail"
          @open-receipt="openReceipt"
          @open-transfer-dialog="openTransferDialog"
          @copy-account-number="(num) => void copyAccountNumber(num)"
          @download-transfer-proof="
            (item) => void state.downloadTransferProof(item)
          "
        />
      </CardContent>
      <CardFooter plain />
    </Card>

    <MyFinanceDialogs
      v-model:bill-filter-open="billFilterOpen"
      v-model:payment-filter-open="paymentFilterOpen"
      v-model:savings-filter-open="savingsFilterOpen"
      v-model:bill-detail-open="billDetailOpen"
      v-model:receipt-open="receiptOpen"
      v-model:transfer-dialog-open="state.transferDialogOpen.value"
      v-model:bill-status-filter="state.billStatusFilter.value"
      v-model:bill-schedule-filter="state.billScheduleFilter.value"
      v-model:payment-status-filter="state.paymentStatusFilter.value"
      v-model:payment-date-range="state.paymentDateRange.value"
      v-model:savings-type-filter="state.savingsTypeFilter.value"
      v-model:savings-status-filter="state.savingsStatusFilter.value"
      v-model:savings-date-range="state.savingsDateRange.value"
      :selected-bill="selectedBill"
      :receipt-payment-id="receiptPaymentId"
      :bank-accounts="state.bankAccounts.value"
      :transferable-bills="state.transferableBills.value"
      :transfer-submitting="
        state.createTransferConfirmationMutation.isPending.value
      "
      :transfer-dialog-error="transferDialogError"
      @reset-bill-filters="state.resetBillFilters"
      @reset-payment-filters="state.resetPaymentFilters"
      @reset-savings-filters="state.resetSavingsFilters"
      @submit-transfer-confirmation="handleSubmitTransferConfirmation"
    />
  </div>
</template>
