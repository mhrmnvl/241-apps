<script setup lang="ts">
import { useId } from 'vue'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { BILL_STATUS_LABELS } from '@/features/finance/shared/config'
import type { StudentBillItem } from '@/features/finance/shared/types'

defineProps<{
  inline?: boolean
}>()

const status = defineModel<'ALL' | StudentBillItem['status']>('status', {
  required: true,
})
const schedule = defineModel<'ALL' | 'OVERDUE'>('schedule', {
  required: true,
})

const statusId = useId()
const scheduleId = useId()
</script>

<template>
  <FloatingLabelField
    label="Status"
    :for="statusId"
    :class="inline ? 'w-fit min-w-36' : undefined"
    floating
  >
    <Select
      v-model="status"
      data-testid="my-bills-status-filter"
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
          v-for="(label, key) in BILL_STATUS_LABELS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Jadwal Cicilan"
    :for="scheduleId"
    :class="inline ? 'w-fit min-w-40' : undefined"
    floating
  >
    <Select
      v-model="schedule"
      data-testid="my-bills-schedule-filter"
    >
      <SelectTrigger
        :id="scheduleId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Jadwal</SelectItem>
        <SelectItem value="OVERDUE">Menunggak Saja</SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
