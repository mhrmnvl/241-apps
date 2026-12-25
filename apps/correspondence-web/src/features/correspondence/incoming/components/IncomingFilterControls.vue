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
import {
  DISPOSITION_FILTER_LABELS,
  INCOMING_URGENCY_LABELS,
} from '../schemas/incomingSchemas'
import type { DispositionStatusFilter, IncomingLetterUrgency } from '../types'

withDefaults(
  defineProps<{
    yearFilter: number | 'ALL'
    yearOptions: number[]
    urgencyFilter: 'ALL' | IncomingLetterUrgency
    dispositionStatusFilter: 'ALL' | DispositionStatusFilter
    inline?: boolean
  }>(),
  {
    inline: false,
  },
)

const emit = defineEmits<{
  'update:yearFilter': [value: number | 'ALL']
  'update:urgencyFilter': [value: 'ALL' | IncomingLetterUrgency]
  'update:dispositionStatusFilter': [value: 'ALL' | DispositionStatusFilter]
}>()

const yearFilterId = useId()
const urgencyFilterId = useId()
const dispositionFilterId = useId()

const URGENCY_OPTIONS = Object.entries(INCOMING_URGENCY_LABELS) as [
  IncomingLetterUrgency,
  string,
][]
const DISPOSITION_OPTIONS = Object.entries(DISPOSITION_FILTER_LABELS) as [
  DispositionStatusFilter,
  string,
][]

function handleYearChange(value: AcceptableValue): void {
  if (value === 'ALL') {
    emit('update:yearFilter', 'ALL')
    return
  }
  const parsed = Number(value)
  if (Number.isInteger(parsed) && parsed >= 2000) {
    emit('update:yearFilter', parsed)
  }
}

function handleUrgencyChange(value: AcceptableValue): void {
  if (
    value === 'ALL' ||
    value === 'NORMAL' ||
    value === 'IMPORTANT' ||
    value === 'URGENT'
  ) {
    emit('update:urgencyFilter', value)
  }
}

function handleDispositionChange(value: AcceptableValue): void {
  if (
    value === 'ALL' ||
    value === 'NONE' ||
    value === 'PENDING' ||
    value === 'IN_PROGRESS' ||
    value === 'COMPLETED'
  ) {
    emit('update:dispositionStatusFilter', value)
  }
}
</script>

<template>
  <FloatingLabelField
    label="Tahun"
    :for="yearFilterId"
    :class="inline ? 'w-fit min-w-28' : undefined"
    floating
  >
    <Select
      :model-value="String(yearFilter)"
      :data-testid="inline ? 'year-filter-select' : undefined"
      @update:model-value="handleYearChange"
    >
      <SelectTrigger
        :id="yearFilterId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Tahun</SelectItem>
        <SelectItem
          v-for="year in yearOptions"
          :key="year"
          :value="String(year)"
        >
          {{ year }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Sifat"
    :for="urgencyFilterId"
    :class="inline ? 'w-fit min-w-32' : undefined"
    floating
  >
    <Select
      :model-value="urgencyFilter"
      :data-testid="inline ? 'urgency-filter-select' : undefined"
      @update:model-value="handleUrgencyChange"
    >
      <SelectTrigger
        :id="urgencyFilterId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Sifat</SelectItem>
        <SelectItem
          v-for="[key, label] in URGENCY_OPTIONS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Disposisi"
    :for="dispositionFilterId"
    :class="inline ? 'w-fit min-w-40' : undefined"
    floating
  >
    <Select
      :model-value="dispositionStatusFilter"
      :data-testid="inline ? 'disposition-filter-select' : undefined"
      @update:model-value="handleDispositionChange"
    >
      <SelectTrigger
        :id="dispositionFilterId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Disposisi</SelectItem>
        <SelectItem
          v-for="[key, label] in DISPOSITION_OPTIONS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
