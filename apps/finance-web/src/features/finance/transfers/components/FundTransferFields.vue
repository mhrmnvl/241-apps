<script setup lang="ts">
import {
  AppCombobox,
  DatePicker,
  FormattedNumberInput,
} from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'

interface SelectOption {
  value: string
  label: string
}

defineProps<{
  cashAccountOptions: SelectOption[]
  operationalFundOptions: SelectOption[]
  submitting?: boolean
}>()
</script>

<template>
  <FloatingField
    v-slot="{ value, handleChange }"
    name="transferDate"
    label="Tanggal Pindah Pos"
    required
    always-float
  >
    <FormControl>
      <DatePicker
        :model-value="typeof value === 'string' ? value : ''"
        allow-future-dates
        :disabled="submitting"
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
        data-testid="ft-cash-select"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="fromFundId"
    label="Dari Pos Dana"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="operationalFundOptions"
        :disabled="submitting"
        placeholder="Pilih pos asal"
        data-testid="ft-from-fund-select"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="toFundId"
    label="Ke Pos Dana"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="operationalFundOptions"
        :disabled="submitting"
        placeholder="Pilih pos tujuan"
        data-testid="ft-to-fund-select"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="amount"
    label="Nominal"
    required
    always-float
    class="sm:col-span-2"
  >
    <FormControl>
      <FormattedNumberInput
        :model-value="value"
        prefix="Rp "
        thousands
        numeric
        data-testid="ft-amount-input"
        :disabled="submitting"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="description"
    label="Uraian Pindah Pos"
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
</template>
