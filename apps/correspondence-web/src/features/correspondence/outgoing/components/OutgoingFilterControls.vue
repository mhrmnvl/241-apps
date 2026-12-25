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
import type { LetterCategoryWithSequence } from '@/features/correspondence/templates/types'
import { OUTGOING_STATUS_LABELS } from '../schemas/outgoingSchemas'
import type { OutgoingLetterStatus } from '../types'

withDefaults(
  defineProps<{
    yearFilter: number | 'ALL'
    yearOptions: number[]
    categoryFilter: string
    categories: LetterCategoryWithSequence[]
    statusFilter: 'ALL' | OutgoingLetterStatus
    inline?: boolean
  }>(),
  {
    inline: false,
  },
)

const emit = defineEmits<{
  'update:yearFilter': [value: number | 'ALL']
  'update:categoryFilter': [value: string]
  'update:statusFilter': [value: 'ALL' | OutgoingLetterStatus]
}>()

const yearFilterId = useId()
const categoryFilterId = useId()
const statusFilterId = useId()

const STATUS_OPTIONS = Object.entries(OUTGOING_STATUS_LABELS) as [
  OutgoingLetterStatus,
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

function handleCategoryChange(value: AcceptableValue): void {
  if (typeof value === 'string') {
    emit('update:categoryFilter', value)
  }
}

function handleStatusChange(value: AcceptableValue): void {
  if (
    value === 'ALL' ||
    value === 'DRAFT' ||
    value === 'RESERVED' ||
    value === 'ISSUED' ||
    value === 'VOIDED'
  ) {
    emit('update:statusFilter', value)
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
    label="Kategori"
    :for="categoryFilterId"
    :class="inline ? 'w-fit min-w-40' : undefined"
    floating
  >
    <Select
      :model-value="categoryFilter"
      @update:model-value="handleCategoryChange"
    >
      <SelectTrigger
        :id="categoryFilterId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Kategori</SelectItem>
        <SelectItem
          v-for="cat in categories"
          :key="cat.id"
          :value="cat.id"
        >
          {{ cat.code }} — {{ cat.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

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
