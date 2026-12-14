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
  fundOptions: SelectOption[]
  submitting?: boolean
}>()
</script>

<template>
  <FloatingField
    v-slot="{ value, handleChange }"
    name="transferDate"
    label="Tanggal Pindah Kas"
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
    name="fundId"
    label="Pos Dana"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="fundOptions"
        :disabled="submitting"
        placeholder="Pilih pos dana"
        data-testid="ct-fund-select"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="fromCashAccountId"
    label="Dari Akun Kas / Bank"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="cashAccountOptions"
        :disabled="submitting"
        placeholder="Pilih akun kas asal"
        data-testid="ct-from-select"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="toCashAccountId"
    label="Ke Akun Kas / Bank"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="cashAccountOptions"
        :disabled="submitting"
        placeholder="Pilih akun kas tujuan"
        data-testid="ct-to-select"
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
        data-testid="ct-amount-input"
        :disabled="submitting"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="description"
    label="Uraian Pindah Kas"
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
