<script setup lang="ts">
import {
  formatMonthYear,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { FormDialog } from '@mts241alikhlash/ui'
import { computed } from 'vue'
import type {
  AccountItem,
  CashAccountItem,
  FundItem,
  PayrollRunIntegrationItem,
  PostPayrollRunPayload,
} from '../../shared/types'
import { usePayrollPostForm } from '../composables/usePayrollPostForm'
import PayrollAllocationsSection from './PayrollAllocationsSection.vue'
import PayrollPostHeaderFields from './PayrollPostHeaderFields.vue'

const props = defineProps<{
  open: boolean
  run: PayrollRunIntegrationItem | null
  cashAccounts: CashAccountItem[]
  accounts: AccountItem[]
  funds: FundItem[]
  submitting: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: PostPayrollRunPayload]
}>()

const {
  cashAccountId,
  transactionDate,
  recoveryAccountCode,
  allocations,
  validationError,
  activeCashAccounts,
  operationalFunds,
  recoveryAccounts,
  isNegativeDelta,
  targetAbsDelta,
  allocationTotal,
  difference,
  canSubmit,
  addAllocationRow,
  removeAllocationRow,
  updateRowFund,
  updateRowAmount,
  handleSubmit,
} = usePayrollPostForm({
  open: computed(() => props.open),
  run: computed(() => props.run),
  cashAccounts: computed(() => props.cashAccounts),
  accounts: computed(() => props.accounts),
  funds: computed(() => props.funds),
  submitting: computed(() => props.submitting),
  onSubmit: (payload) => emit('submit', payload),
})

const description = computed(() =>
  props.run
    ? `Periode ${formatMonthYear(props.run.year, props.run.month)} (#${props.run.sequence}) dengan selisih bersih ${formatRupiah(props.run.deltaNet)}.`
    : undefined,
)
</script>

<template>
  <FormDialog
    :open="open"
    :title="
      isNegativeDelta
        ? 'Posting Koreksi Turun Gaji'
        : 'Posting Pengeluaran Daftar Gaji'
    "
    :description="description"
    submit-label="Posting ke Jurnal"
    submitting-label="Memposting..."
    submit-test-id="submit-post-payroll"
    :submitting="submitting"
    :submit-disabled="!canSubmit"
    :error-message="errorMessage ?? validationError"
    size="xl"
    data-testid="payroll-post-dialog"
    @update:open="emit('update:open', $event)"
    @submit="handleSubmit"
  >
    <PayrollPostHeaderFields
      v-model:cash-account-id="cashAccountId"
      v-model:transaction-date="transactionDate"
      v-model:recovery-account-code="recoveryAccountCode"
      :active-cash-accounts="activeCashAccounts"
      :recovery-accounts="recoveryAccounts"
      :is-negative-delta="isNegativeDelta"
      :submitting="submitting"
    />

    <PayrollAllocationsSection
      :allocations="allocations"
      :operational-funds="operationalFunds"
      :target-abs-delta="targetAbsDelta"
      :allocation-total="allocationTotal"
      :difference="difference"
      :submitting="submitting"
      @add-row="addAllocationRow"
      @remove-row="removeAllocationRow"
      @update-fund="updateRowFund"
      @update-amount="updateRowAmount"
    />
  </FormDialog>
</template>
