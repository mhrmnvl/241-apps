<script setup lang="ts">
import { useId } from 'vue'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { DISPOSITION_STATUS_LABELS } from '@/features/correspondence/incoming/schemas/incomingSchemas'
import type { DispositionStatus } from '../types'

withDefaults(
  defineProps<{
    statusFilter: 'ALL' | DispositionStatus
    inline?: boolean
  }>(),
  {
    inline: false,
  },
)

const emit = defineEmits<{
  'update:statusFilter': [value: 'ALL' | DispositionStatus]
}>()

const statusFilterId = useId()

const STATUS_OPTIONS = Object.entries(DISPOSITION_STATUS_LABELS) as [
  DispositionStatus,
  string,
][]

function handleStatusChange(value: AcceptableValue): void {
  if (
    value === 'ALL' ||
    value === 'PENDING' ||
    value === 'IN_PROGRESS' ||
    value === 'COMPLETED'
  ) {
    emit('update:statusFilter', value)
  }
}
</script>

<template>
  <FloatingLabelField
    label="Status"
    :for="statusFilterId"
    :class="inline ? 'w-fit min-w-36' : undefined"
    floating
  >
    <Select
      :model-value="statusFilter"
      :data-testid="inline ? 'status-filter-select' : undefined"
      @update:model-value="handleStatusChange"
    >
      <SelectTrigger
        :id="statusFilterId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Status</SelectItem>
        <SelectItem
          v-for="[key, label] in STATUS_OPTIONS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
