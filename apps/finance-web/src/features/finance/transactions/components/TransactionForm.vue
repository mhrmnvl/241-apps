<script setup lang="ts">
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type {
  CashAccountItem,
  CashTransactionItem,
  CreateCashTransactionPayload,
  FundItem,
  UpdateCashTransactionPayload,
} from '../../shared/types'
import { useTransactionForm } from '../composables/useTransactionForm'
import TransactionActionOptions from './TransactionActionOptions.vue'
import TransactionPrimaryFields from './TransactionPrimaryFields.vue'
import TransactionProofField from './TransactionProofField.vue'

const props = defineProps<{
  editing: CashTransactionItem | null
  cashAccounts: CashAccountItem[]
  funds: FundItem[]
  canSubmit: boolean
  canApprove: boolean
  submitting?: boolean
  errorMessage?: string | null
  overBudgetRequired?: boolean
}>()

const emit = defineEmits<{
  create: [
    payload: {
      data: CreateCashTransactionPayload
      proofFile: File | null
    },
  ]
  update: [
    payload: {
      id: string
      data: UpdateCashTransactionPayload
      proofFile: File | null
    },
  ]
}>()

const {
  values,
  setFieldValue,
  operationalFundOptions,
  cashAccountOptions,
  categoryOptions,
  proofFile,
  proofError,
  confirmOverBudget,
  handleProofChange,
  clearProof,
  handleApproveToggle,
  onSubmit,
} = useTransactionForm(props, {
  onCreate: (payload) => emit('create', payload),
  onUpdate: (payload) => emit('update', payload),
})
</script>

<template>
  <form
    id="transaction-form"
    class="grid gap-4 sm:grid-cols-2"
    @submit.prevent="onSubmit"
  >
    <Alert
      v-if="errorMessage"
      variant="destructive"
      role="alert"
      class="sm:col-span-2"
    >
      <AlertDescription>{{ errorMessage }}</AlertDescription>
    </Alert>

    <TransactionPrimaryFields
      :editing="Boolean(editing)"
      :submitting="submitting"
      :has-selected-fund="Boolean(values.fundId)"
      :cash-account-options="cashAccountOptions"
      :operational-fund-options="operationalFundOptions"
      :category-options="categoryOptions"
    />

    <FloatingField
      v-slot="{ componentField }"
      name="counterparty"
      label="Pihak Terkait (Opsional)"
      class="sm:col-span-2"
    >
      <FormControl>
        <Input
          v-bind="componentField"
          name="counterparty"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="description"
      label="Uraian Transaksi"
      required
      class="sm:col-span-2"
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          name="description"
          rows="3"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>

    <TransactionProofField
      :file-name="proofFile?.name ?? editing?.proofFile?.originalName ?? null"
      :clearable="Boolean(proofFile)"
      :error-message="proofError"
      :disabled="submitting"
      @change="handleProofChange"
      @clear="clearProof"
    />

    <TransactionActionOptions
      :show-workflow-options="
        !editing && values.direction === 'OUTFLOW' && (canSubmit || canApprove)
      "
      :can-submit="canSubmit"
      :can-approve="canApprove"
      :submit-immediately="values.submitImmediately"
      :approve-immediately="values.approveImmediately"
      :over-budget-required="overBudgetRequired"
      :confirm-over-budget="confirmOverBudget"
      :submitting="submitting"
      @update:submit-immediately="setFieldValue('submitImmediately', $event)"
      @update:approve-immediately="handleApproveToggle"
      @update:confirm-over-budget="confirmOverBudget = $event"
    />
  </form>
</template>
