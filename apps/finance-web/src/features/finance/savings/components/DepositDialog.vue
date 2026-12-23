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
  DepositSavingsPayload,
  StudentRefItem,
} from '../../shared/types'
import { useDepositDialogForm } from '../composables/useDepositDialogForm'
import DepositOpeningBalanceSection from './DepositOpeningBalanceSection.vue'

const props = defineProps<{
  open: boolean
  students: StudentRefItem[]
  cashAccounts: CashAccountItem[]
  fixedUserId?: string
  fixedStudentLabel?: string
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: DepositSavingsPayload]
}>()

const {
  studentOptions,
  cashAccountOptions,
  values,
  setFieldValue,
  handleStudentChange,
  onSubmit,
} = useDepositDialogForm(props, (payload) => emit('submit', payload))
</script>

<template>
  <FormDialog
    :open="open"
    title="Setor Tabungan Santri"
    description="Catat setoran tabungan santri atau saldo awal migrasi tabungan per santri."
    data-testid="savings-deposit-dialog"
    submit-label="Simpan Setoran"
    submitting-label="Menyimpan..."
    submit-test-id="submit-deposit-button"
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
          data-testid="deposit-student-select"
          @update:model-value="handleStudentChange"
        />
      </FormControl>
    </FloatingField>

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
          data-testid="deposit-date-input"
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
          data-testid="deposit-cash-account-select"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="amount"
      label="Nominal Setoran"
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
          data-testid="deposit-amount-input"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <DepositOpeningBalanceSection
      :checked="Boolean(values.isOpeningBalance)"
      :disabled="submitting"
      @update:checked="(val) => setFieldValue('isOpeningBalance', val)"
    />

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
