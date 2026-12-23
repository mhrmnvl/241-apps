<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import {
  AppCombobox,
  FormattedNumberInput,
  type ComboboxOption,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { PAYER_KINDS } from '../../shared/config'
import type { FeePackageItem, StudentBillItem } from '../../shared/types'

defineProps<{
  payerKind: StudentBillItem['payerKind']
  mode: 'FEE_TYPE' | 'FEE_PACKAGE'
  payerOptions: ComboboxOption[]
  activeFeeTypeOptions: ComboboxOption[]
  activeFeePackageOptions: ComboboxOption[]
  selectedFeePackage: FeePackageItem | null
  selectedPackageTotal: number
  submitting?: boolean
}>()

const emit = defineEmits<{
  selectPayerKind: [kind: StudentBillItem['payerKind']]
  selectMode: [mode: 'FEE_TYPE' | 'FEE_PACKAGE']
  feeTypeChange: [value: string | null | undefined]
}>()
</script>

<template>
  <div
    role="group"
    aria-label="Jenis Pembayar"
    class="flex flex-wrap gap-2"
  >
    <Button
      type="button"
      :variant="payerKind === PAYER_KINDS.STUDENT ? 'default' : 'outline'"
      :disabled="submitting"
      data-testid="issue-payer-student"
      @click="emit('selectPayerKind', PAYER_KINDS.STUDENT)"
    >
      Santri Aktif
    </Button>
    <Button
      type="button"
      :variant="payerKind === PAYER_KINDS.APPLICANT ? 'default' : 'outline'"
      :disabled="submitting"
      data-testid="issue-payer-applicant"
      @click="emit('selectPayerKind', PAYER_KINDS.APPLICANT)"
    >
      Pendaftar PSB
    </Button>
  </div>

  <div
    role="group"
    aria-label="Sumber Item Tagihan"
    class="flex flex-wrap gap-2"
  >
    <Button
      type="button"
      :variant="mode === 'FEE_TYPE' ? 'default' : 'outline'"
      :disabled="submitting"
      data-testid="issue-mode-fee-type"
      @click="emit('selectMode', 'FEE_TYPE')"
    >
      Jenis Biaya Tunggal
    </Button>
    <Button
      type="button"
      :variant="mode === 'FEE_PACKAGE' ? 'default' : 'outline'"
      :disabled="submitting"
      data-testid="issue-mode-fee-package"
      @click="emit('selectMode', 'FEE_PACKAGE')"
    >
      Paket Biaya PPDB
    </Button>
  </div>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="payerUserId"
    :label="payerKind === 'APPLICANT' ? 'Pendaftar PSB' : 'Santri Aktif'"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="payerOptions"
        :disabled="submitting"
        placeholder="Cari nama atau kode"
        data-testid="issue-payer-select"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-if="mode === 'FEE_TYPE'"
    v-slot="{ value }"
    name="feeTypeId"
    label="Jenis Biaya"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="activeFeeTypeOptions"
        :disabled="submitting"
        placeholder="Pilih jenis biaya"
        data-testid="issue-fee-type-select"
        @update:model-value="emit('feeTypeChange', $event)"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-else
    v-slot="{ value, handleChange }"
    name="feePackageId"
    label="Paket Biaya PPDB"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="activeFeePackageOptions"
        :disabled="submitting"
        placeholder="Pilih paket biaya PPDB"
        data-testid="issue-fee-package-select"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-if="mode === 'FEE_TYPE'"
    v-slot="{ value, handleChange }"
    name="amount"
    label="Nominal Tagihan"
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
        data-testid="issue-amount-input"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <div
    v-else-if="selectedFeePackage"
    class="rounded-md border bg-muted/30 px-3 py-2 text-control"
  >
    <p class="font-medium text-foreground">
      {{ selectedFeePackage.items.length }} komponen biaya · Total
      <span class="tabular-nums">{{ formatRupiah(selectedPackageTotal) }}</span>
    </p>
    <p class="text-muted-foreground">
      Maksimal cicilan: {{ selectedFeePackage.maxInstallmentSemesters }}
      semester
    </p>
  </div>
</template>
