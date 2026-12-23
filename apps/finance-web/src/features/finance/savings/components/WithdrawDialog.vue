<script setup lang="ts">
import {
  AppCombobox,
  DatePicker,
  FormDialog,
  FormattedNumberInput,
} from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type {
  CashAccountItem,
  StudentRefItem,
  StudentSavingsAccountItem,
  WithdrawSavingsPayload,
} from '../../shared/types'
import { useWithdrawDialogForm } from '../composables/useWithdrawDialogForm'
import WithdrawBalanceBanner from './WithdrawBalanceBanner.vue'

const props = defineProps<{
  open: boolean
  students: StudentRefItem[]
  accountsByUserId: ReadonlyMap<string, StudentSavingsAccountItem>
  cashAccounts: CashAccountItem[]
  canReadSavings: boolean
  fixedUserId?: string
  fixedStudentLabel?: string
  fixedBalance?: number
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: WithdrawSavingsPayload]
}>()

const {
  studentOptions,
  cashAccountOptions,
  studentBalanceQuery,
  currentBalance,
  balanceUnavailable,
  values,
  handleStudentChange,
  onSubmit,
} = useWithdrawDialogForm(props, (payload) => emit('submit', payload))
</script>

<template>
  <FormDialog
    :open="open"
    title="Tarik Tabungan Santri"
    description="Catat penarikan tabungan santri sesuai saldo tabungan yang tersedia."
    data-testid="savings-withdraw-dialog"
    submit-label="Simpan Penarikan"
    submitting-label="Menyimpan..."
    submit-test-id="submit-withdraw-button"
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <div
      v-if="fixedUserId"
      class="rounded-md border bg-muted/30 px-3 py-2 text-control"
    >
      <p class="text-muted-foreground">Santri</p>
      <p class="font-medium text-foreground">
        {{ fixedStudentLabel || fixedUserId }}
      </p>
    </div>

    <FloatingField
      v-else
      v-slot="{ value }"
      name="userId"
      label="Santri"
      required
      always-float
    >
      <FormControl>
        <AppCombobox
          :model-value="typeof value === 'string' ? value : ''"
          :options="studentOptions"
          :disabled="submitting"
          placeholder="Cari nama atau NIS santri"
          data-testid="withdraw-student-select"
          @update:model-value="handleStudentChange"
        />
      </FormControl>
    </FloatingField>

    <WithdrawBalanceBanner
      v-if="values.userId && !balanceUnavailable"
      :current-balance="currentBalance"
      :is-error="studentBalanceQuery.isError.value"
      :is-pending="studentBalanceQuery.isPending.value"
      @retry="() => void studentBalanceQuery.refetch()"
    />

    <FloatingField
      v-slot="{ value, handleChange }"
      name="transactionDate"
      label="Tanggal Transaksi"
      required
      always-float
    >
      <FormControl>
        <DatePicker
          :model-value="typeof value === 'string' ? value : ''"
          allow-future-dates
          :disabled="submitting"
          data-testid="withdraw-date-input"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="cashAccountId"
      label="Akun Kas / Bank"
      required
      always-float
    >
      <FormControl>
        <AppCombobox
          :model-value="typeof value === 'string' ? value : ''"
          :options="cashAccountOptions"
          :disabled="submitting"
          placeholder="Pilih akun kas"
          data-testid="withdraw-cash-account-select"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="amount"
      label="Nominal Penarikan"
      required
      always-float
    >
      <FormControl>
        <FormattedNumberInput
          :model-value="value"
          prefix="Rp "
          thousands
          numeric
          :disabled="submitting"
          data-testid="withdraw-amount-input"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="note"
      label="Catatan (Opsional)"
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          name="note"
          rows="2"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
