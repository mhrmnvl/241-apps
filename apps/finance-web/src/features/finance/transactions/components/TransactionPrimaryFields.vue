<script setup lang="ts">
import {
  AppCombobox,
  DatePicker,
  FormattedNumberInput,
} from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { CATEGORY_DIRECTION_LABELS } from '../../shared/config'

interface SelectOption {
  value: string
  label: string
}

defineProps<{
  editing: boolean
  submitting?: boolean
  hasSelectedFund: boolean
  cashAccountOptions: SelectOption[]
  operationalFundOptions: SelectOption[]
  categoryOptions: SelectOption[]
}>()
</script>

<template>
  <FloatingField
    v-slot="{ value, handleChange }"
    name="direction"
    label="Arah Transaksi"
    required
  >
    <Select
      :model-value="value"
      :disabled="editing || submitting"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem value="INFLOW">
          {{ CATEGORY_DIRECTION_LABELS.INFLOW }}
        </SelectItem>
        <SelectItem value="OUTFLOW">
          {{ CATEGORY_DIRECTION_LABELS.OUTFLOW }}
        </SelectItem>
      </SelectContent>
    </Select>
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
        data-testid="tx-cash-select"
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
        :options="operationalFundOptions"
        :disabled="submitting"
        placeholder="Pilih pos dana"
        data-testid="tx-fund-select"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="categoryId"
    label="Kategori Transaksi"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="categoryOptions"
        :disabled="!hasSelectedFund || submitting"
        :placeholder="
          hasSelectedFund
            ? 'Pilih kategori transaksi'
            : 'Pilih pos dana terlebih dahulu'
        "
        data-testid="tx-category-select"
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
  >
    <FormControl>
      <FormattedNumberInput
        :model-value="value"
        prefix="Rp "
        thousands
        numeric
        data-testid="tx-amount-input"
        :disabled="submitting"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>
</template>
