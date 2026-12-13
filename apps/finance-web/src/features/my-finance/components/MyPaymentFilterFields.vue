<script setup lang="ts">
import { useId } from 'vue'
import { DateRangePicker } from '@mts241alikhlash/ui'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { PAYMENT_STATUS_LABELS } from '@/features/finance/shared/config'
import type {
  DateRangeValue,
  StudentPaymentItem,
} from '@/features/finance/shared/types'

defineProps<{
  inline?: boolean
}>()

const status = defineModel<'ALL' | StudentPaymentItem['status']>('status', {
  required: true,
})
const dateRange = defineModel<DateRangeValue>('dateRange', { required: true })

const statusId = useId()
const dateId = useId()
</script>

<template>
  <FloatingLabelField
    label="Status"
    :for="statusId"
    :class="inline ? 'w-fit min-w-32' : undefined"
    floating
  >
    <Select
      v-model="status"
      data-testid="my-payments-status-filter"
    >
      <SelectTrigger
        :id="statusId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Status</SelectItem>
        <SelectItem
          v-for="(label, key) in PAYMENT_STATUS_LABELS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    :label="inline ? 'Tanggal' : 'Rentang Tanggal'"
    :for="dateId"
    :class="inline ? 'w-fit min-w-44' : undefined"
    floating
  >
    <DateRangePicker
      :id="dateId"
      v-model="dateRange"
    />
  </FloatingLabelField>
</template>
