<script setup lang="ts">
import { useId } from 'vue'
import {
  AppCombobox,
  FormattedNumberInput,
  type ComboboxOption,
} from '@mts241alikhlash/ui'
import {
  FloatingField,
  FloatingLabelField,
  FormControl,
} from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { BILLING_CYCLE_LABELS } from '../../shared/config'

defineProps<{
  operationalFundOptions: ComboboxOption[]
  inflowCategoryOptions: ComboboxOption[]
  receivableCoaOptions: ComboboxOption[]
  revenueCoaOptions: ComboboxOption[]
  fundSelected: boolean
  isActive: boolean
  submitting?: boolean
}>()

const emit = defineEmits<{
  fundChange: [value: string | null | undefined]
  categoryChange: [value: string | null | undefined]
  'update:isActive': [value: boolean]
}>()

const switchId = useId()
</script>

<template>
  <FloatingField
    v-slot="{ value }"
    name="fundId"
    label="Pos Dana Operasional"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="operationalFundOptions"
        :disabled="submitting"
        placeholder="Pilih pos dana"
        data-testid="fee-type-fund-select"
        @update:model-value="emit('fundChange', $event)"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value }"
    name="categoryId"
    label="Kategori Pemasukan"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="inflowCategoryOptions"
        :disabled="!fundSelected || submitting"
        placeholder="Pilih kategori pemasukan"
        data-testid="fee-type-category-select"
        @update:model-value="emit('categoryChange', $event)"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="receivableCoaId"
    label="Akun Piutang (Aset)"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="receivableCoaOptions"
        :disabled="submitting"
        placeholder="Pilih akun piutang"
        data-testid="fee-type-receivable-coa-select"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="revenueCoaId"
    label="Akun Pendapatan"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="revenueCoaOptions"
        :disabled="submitting"
        placeholder="Pilih akun pendapatan"
        data-testid="fee-type-revenue-coa-select"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="billingCycle"
    label="Siklus Penagihan"
    required
  >
    <Select
      :model-value="typeof value === 'string' ? value : ''"
      :disabled="submitting"
      data-testid="fee-type-cycle-select"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="(label, key) in BILLING_CYCLE_LABELS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="defaultAmount"
    label="Tarif Default"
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
        data-testid="fee-type-amount-input"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingLabelField
    label="Status"
    :for="switchId"
    floating
  >
    <Select
      :model-value="isActive ? 'ACTIVE' : 'INACTIVE'"
      :disabled="submitting"
      @update:model-value="(val) => emit('update:isActive', val === 'ACTIVE')"
    >
      <SelectTrigger
        :id="switchId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ACTIVE">Aktif</SelectItem>
        <SelectItem value="INACTIVE">Nonaktif</SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
