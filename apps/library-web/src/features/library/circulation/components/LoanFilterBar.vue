<script setup lang="ts">
import { useId } from 'vue'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { Label } from '@mts241alikhlash/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import { BORROWER_TYPE_LABELS, LOAN_STATUS_LABELS } from '@/shared/labels'
import type { BorrowerType, LoanStatus } from '../types'

defineProps<{
  status: LoanStatus | 'ALL'
  borrowerType: BorrowerType | 'ALL'
  overdueOnly: boolean
  fullWidth?: boolean
}>()

const emit = defineEmits<{
  'update:status': [value: LoanStatus | 'ALL']
  'update:borrowerType': [value: BorrowerType | 'ALL']
  'update:overdueOnly': [value: boolean]
}>()

const overdueId = useId()
const statusOptions: readonly LoanStatus[] = ['ACTIVE', 'RETURNED', 'LOST']
const typeOptions: readonly BorrowerType[] = ['STUDENT', 'EMPLOYEE']

function onStatusChange(val: AcceptableValue) {
  if (
    val === 'ALL' ||
    val === 'ACTIVE' ||
    val === 'RETURNED' ||
    val === 'LOST'
  ) {
    emit('update:status', val)
  }
}

function onTypeChange(val: AcceptableValue) {
  if (val === 'ALL' || val === 'STUDENT' || val === 'EMPLOYEE') {
    emit('update:borrowerType', val)
  }
}
</script>

<template>
  <Select
    :model-value="status"
    @update:model-value="onStatusChange"
  >
    <SelectTrigger
      aria-label="Filter status pinjaman"
      :class="fullWidth ? 'w-full' : 'w-36'"
    >
      <SelectValue />
    </SelectTrigger>
    <SelectContent>
      <SelectItem value="ALL">Semua status</SelectItem>
      <SelectItem
        v-for="opt in statusOptions"
        :key="opt"
        :value="opt"
      >
        {{ LOAN_STATUS_LABELS[opt] }}
      </SelectItem>
    </SelectContent>
  </Select>

  <Select
    :model-value="borrowerType"
    @update:model-value="onTypeChange"
  >
    <SelectTrigger
      aria-label="Filter tipe peminjam"
      :class="fullWidth ? 'w-full' : 'w-32'"
    >
      <SelectValue />
    </SelectTrigger>
    <SelectContent>
      <SelectItem value="ALL">Semua tipe</SelectItem>
      <SelectItem
        v-for="opt in typeOptions"
        :key="opt"
        :value="opt"
      >
        {{ BORROWER_TYPE_LABELS[opt] }}
      </SelectItem>
    </SelectContent>
  </Select>

  <div class="flex h-[var(--control-h-md)] items-center gap-2 px-2">
    <Checkbox
      :id="overdueId"
      :model-value="overdueOnly"
      @update:model-value="emit('update:overdueOnly', Boolean($event))"
    />
    <Label :for="overdueId">Terlambat saja</Label>
  </div>
</template>
