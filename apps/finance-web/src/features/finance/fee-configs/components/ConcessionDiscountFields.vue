<script setup lang="ts">
import { useId } from 'vue'
import { DatePicker, FormattedNumberInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  FloatingField,
  FloatingLabelField,
  FormControl,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { DISCOUNT_TYPE_LABELS } from '../../shared/config'
import type { StudentFeeConcessionItem } from '../../shared/types'

defineProps<{
  discountType: StudentFeeConcessionItem['discountType']
  effectiveTo: string
  isActive: boolean
  submitting?: boolean
}>()

const emit = defineEmits<{
  clearEffectiveTo: []
  'update:isActive': [value: boolean]
}>()

const switchId = useId()
</script>

<template>
  <FloatingField
    v-slot="{ value, handleChange }"
    name="discountType"
    label="Jenis Potongan"
    required
  >
    <Select
      :model-value="typeof value === 'string' ? value : ''"
      :disabled="submitting"
      data-testid="concession-discount-type-select"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="(label, key) in DISCOUNT_TYPE_LABELS"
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
    name="discountValue"
    :label="
      discountType === 'PERCENTAGE'
        ? 'Persentase Potongan (%)'
        : 'Nominal Potongan'
    "
    required
    always-float
  >
    <FormControl>
      <FormattedNumberInput
        v-if="discountType === 'FIXED_AMOUNT'"
        :model-value="value"
        prefix="Rp "
        thousands
        numeric
        :disabled="submitting"
        data-testid="concession-discount-value-input"
        @update:model-value="handleChange"
      />
      <Input
        v-else
        type="number"
        step="1"
        min="1"
        max="100"
        :model-value="
          typeof value === 'number' || typeof value === 'string' ? value : ''
        "
        :disabled="submitting"
        data-testid="concession-discount-value-input"
        @update:model-value="(val) => handleChange(Number(val))"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="effectiveFrom"
    label="Berlaku Mulai"
    required
    always-float
  >
    <FormControl>
      <DatePicker
        :model-value="typeof value === 'string' ? value : ''"
        allow-future-dates
        :disabled="submitting"
        data-testid="concession-effective-from-input"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <div class="space-y-1.5">
    <FloatingField
      v-slot="{ value, handleChange }"
      name="effectiveTo"
      label="Berlaku Sampai"
      always-float
    >
      <FormControl>
        <DatePicker
          :model-value="typeof value === 'string' ? value : ''"
          allow-future-dates
          :disabled="submitting"
          data-testid="concession-effective-to-input"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>
    <Button
      v-if="effectiveTo"
      type="button"
      variant="ghost"
      size="xs"
      :disabled="submitting"
      @click="emit('clearEffectiveTo')"
    >
      Hapus Tanggal Berakhir
    </Button>
  </div>

  <FloatingField
    v-slot="{ componentField }"
    name="reason"
    label="Alasan / Dasar Keringanan"
    required
    class="sm:col-span-2"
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
