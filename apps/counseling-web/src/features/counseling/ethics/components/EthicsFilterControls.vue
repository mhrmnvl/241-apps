<script setup lang="ts">
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import { ETHICS_SEVERITY_LABELS } from '@/shared/labels'
import type { EthicsSeverity } from '../types'

defineProps<{
  severity: EthicsSeverity | 'ALL'
  activeFilter: 'ALL' | 'ACTIVE' | 'INACTIVE'
  fullWidth?: boolean
}>()

const emit = defineEmits<{
  'update:severity': [value: EthicsSeverity | 'ALL']
  'update:activeFilter': [value: 'ALL' | 'ACTIVE' | 'INACTIVE']
}>()

const severityOptions: readonly EthicsSeverity[] = [
  'LIGHT',
  'MODERATE',
  'SEVERE',
]

function onSeverityChange(val: AcceptableValue) {
  if (
    val === 'ALL' ||
    val === 'LIGHT' ||
    val === 'MODERATE' ||
    val === 'SEVERE'
  ) {
    emit('update:severity', val)
  }
}

function onActiveChange(val: AcceptableValue) {
  if (val === 'ALL' || val === 'ACTIVE' || val === 'INACTIVE') {
    emit('update:activeFilter', val)
  }
}
</script>

<template>
  <Select
    :model-value="severity"
    @update:model-value="onSeverityChange"
  >
    <SelectTrigger
      aria-label="Filter tingkat pelanggaran"
      :class="fullWidth ? 'w-full' : 'w-40'"
    >
      <SelectValue placeholder="Semua tingkat" />
    </SelectTrigger>
    <SelectContent>
      <SelectItem value="ALL">Semua tingkat</SelectItem>
      <SelectItem
        v-for="opt in severityOptions"
        :key="opt"
        :value="opt"
      >
        {{ ETHICS_SEVERITY_LABELS[opt] }}
      </SelectItem>
    </SelectContent>
  </Select>

  <Select
    :model-value="activeFilter"
    @update:model-value="onActiveChange"
  >
    <SelectTrigger
      aria-label="Filter status aktif"
      :class="fullWidth ? 'w-full' : 'w-36'"
    >
      <SelectValue placeholder="Semua status" />
    </SelectTrigger>
    <SelectContent>
      <SelectItem value="ALL">Semua status</SelectItem>
      <SelectItem value="ACTIVE">Aktif</SelectItem>
      <SelectItem value="INACTIVE">Nonaktif</SelectItem>
    </SelectContent>
  </Select>
</template>
