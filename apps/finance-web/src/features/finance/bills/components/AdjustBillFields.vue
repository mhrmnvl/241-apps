<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { DatePicker, FormattedNumberInput } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { BILL_ADJUSTMENT_KIND_LABELS } from '../../shared/config'
import type { BillLineItem } from '../../shared/types'

defineProps<{
  adjustableItems: BillLineItem[]
  selectedItem: BillLineItem | null
  submitting?: boolean
}>()
</script>

<template>
  <FloatingField
    v-slot="{ value, handleChange }"
    name="itemId"
    label="Item Tagihan"
    required
  >
    <Select
      :model-value="typeof value === 'string' ? value : ''"
      :disabled="submitting"
      data-testid="adjust-item-select"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue placeholder="Pilih item tagihan" />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="item in adjustableItems"
          :key="item.id"
          :value="item.id"
        >
          {{ item.description }} (Sisa {{ formatRupiah(item.remainingAmount) }})
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="kind"
    label="Jenis Koreksi"
    required
  >
    <Select
      :model-value="typeof value === 'string' ? value : ''"
      :disabled="submitting"
      data-testid="adjust-kind-select"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="(label, key) in BILL_ADJUSTMENT_KIND_LABELS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <div class="space-y-1">
    <FloatingField
      v-slot="{ value, handleChange }"
      name="amount"
      label="Nominal Koreksi"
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
          data-testid="adjust-amount-input"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>
    <p
      v-if="selectedItem"
      class="text-control text-muted-foreground tabular-nums"
    >
      Maksimal dapat dikoreksi: {{ formatRupiah(selectedItem.remainingAmount) }}
    </p>
  </div>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="adjustmentDate"
    label="Tanggal Koreksi (Opsional)"
    always-float
  >
    <FormControl>
      <DatePicker
        :model-value="typeof value === 'string' ? value : ''"
        allow-future-dates
        :disabled="submitting"
        data-testid="adjust-date-input"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="reason"
    label="Alasan Koreksi"
    required
  >
    <FormControl>
      <Textarea
        v-bind="componentField"
        name="reason"
        rows="3"
        :disabled="submitting"
      />
    </FormControl>
  </FloatingField>
</template>
