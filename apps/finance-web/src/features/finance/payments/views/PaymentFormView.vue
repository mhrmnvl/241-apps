<script setup lang="ts">
import { FileDropzone, PageCard } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Label } from '@mts241alikhlash/ui/label'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import ReceiptPrintDialog from '../../shared/components/ReceiptPrintDialog.vue'
import PaymentBillsCard from '../components/PaymentBillsCard.vue'
import PaymentPrimaryFields from '../components/PaymentPrimaryFields.vue'
import PaymentRecentHistoryCard from '../components/PaymentRecentHistoryCard.vue'
import QuickIssueBillDialog from '../components/QuickIssueBillDialog.vue'
import { usePaymentForm } from '../composables/usePaymentForm'
import { paymentsService } from '../services/paymentsService'

const {
  values,
  selectedPayerUserId,
  selectedPayerLabel,
  payerOptions,
  queries,
  allocations,
  allocationSubmitted,
  allocationValidation,
  visibleActivityGroups,
  selectedActivityGroup,
  proofFile,
  proofError,
  formError,
  receiptPaymentId,
  receiptOpen,
  quickIssueOpen,
  isSubmitting,
  goBack,
  handlePayerKindChange,
  handlePayerChange,
  handlePaymentMethodChange,
  setItemAllocation,
  fillGroupRemaining,
  fillAllRemaining,
  handleProofChange,
  clearProof,
  openReceipt,
  onSubmit,
} = usePaymentForm()
</script>

<template>
  <PageCard
    title="Catat Pembayaran Loket"
    back-label="Kembali ke pembayaran loket"
    @back="goBack"
  >
    <form
      id="payment-form"
      class="w-full max-w-4xl space-y-4"
      data-testid="payment-form-page"
      @submit.prevent="onSubmit"
    >
      <Alert
        v-if="formError"
        variant="destructive"
        role="alert"
      >
        <AlertDescription>{{ formError }}</AlertDescription>
      </Alert>

      <PaymentPrimaryFields
        :payer-kind="values.payerKind"
        :payer-options="payerOptions"
        :cash-account-options="queries.cashAccountOptions.value"
        :disabled="isSubmitting"
        @payer-kind-change="handlePayerKindChange"
        @payer-change="handlePayerChange"
        @payment-method-change="handlePaymentMethodChange"
      />

      <PaymentBillsCard
        v-model:selected-activity-group="selectedActivityGroup"
        :can-read-bills="queries.canReadBills.value"
        :can-quick-issue-bill="queries.canQuickIssueBill.value"
        :selected-payer-user-id="selectedPayerUserId"
        :is-loading="queries.billsQuery.isPending.value"
        :is-error="queries.billsQuery.isError.value"
        :payable-bills-count="queries.payableBills.value.length"
        :payable-items-count="queries.payableItemsById.value.size"
        :payable-activity-groups="queries.payableActivityGroups.value"
        :visible-activity-groups="visibleActivityGroups"
        :allocations="allocations"
        :allocation-validation="allocationValidation"
        :allocation-submitted="allocationSubmitted"
        :disabled="isSubmitting"
        @open-quick-issue="quickIssueOpen = true"
        @fill-all="fillAllRemaining"
        @refetch-bills="() => void queries.billsQuery.refetch()"
        @fill-group="fillGroupRemaining"
        @set-allocation="setItemAllocation"
      />

      <PaymentRecentHistoryCard
        v-if="selectedPayerUserId && queries.canReadPayments.value"
        :is-loading="queries.payerPaymentsQuery.isPending.value"
        :payments="queries.payerPayments.value"
        @open-receipt="openReceipt"
      />

      <FloatingField
        v-slot="{ componentField }"
        name="note"
        label="Catatan"
      >
        <FormControl>
          <Textarea
            v-bind="componentField"
            name="note"
            rows="2"
            :disabled="isSubmitting"
          />
        </FormControl>
      </FloatingField>

      <div class="space-y-2">
        <Label>Bukti Pembayaran</Label>
        <FileDropzone
          accept=".pdf,.jpg,.jpeg,.png"
          hint="Format PDF, JPG, atau PNG (maks. 5 MB)"
          :file-name="proofFile?.name ?? null"
          :clearable="Boolean(proofFile)"
          :invalid="Boolean(proofError)"
          :disabled="isSubmitting"
          aria-label="Unggah bukti pembayaran"
          @change="handleProofChange"
          @clear="clearProof"
        />
        <p
          v-if="proofError"
          role="alert"
          class="text-control text-destructive"
        >
          {{ proofError }}
        </p>
      </div>
    </form>

    <template #footer>
      <div
        class="flex min-w-0 flex-1 flex-wrap items-center justify-between gap-2"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="isSubmitting"
          @click="goBack"
        >
          Batal
        </Button>
        <Button
          type="submit"
          form="payment-form"
          :disabled="isSubmitting"
          data-testid="submit-payment-form"
        >
          {{ isSubmitting ? 'Menyimpan...' : 'Simpan' }}
        </Button>
      </div>
    </template>

    <template #dialogs>
      <ReceiptPrintDialog
        :open="receiptOpen"
        :payment-id="receiptPaymentId"
        :fetch-receipt="paymentsService.getReceipt"
        query-key-scope="payments"
        @update:open="receiptOpen = $event"
      />
      <QuickIssueBillDialog
        v-if="selectedPayerUserId && queries.canQuickIssueBill.value"
        v-model:open="quickIssueOpen"
        :payer-kind="values.payerKind"
        :payer-user-id="selectedPayerUserId"
        :payer-label="selectedPayerLabel"
        :fee-types="queries.feeTypes.value"
        :fee-packages="queries.feePackages.value"
        :academic-years="queries.academicYears.value"
        :semesters="queries.semesters.value"
      />
    </template>
  </PageCard>
</template>
