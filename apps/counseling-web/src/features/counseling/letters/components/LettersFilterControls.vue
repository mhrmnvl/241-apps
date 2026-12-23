<script setup lang="ts">
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { LETTER_STATUS_LABELS, LETTER_TYPE_LABELS } from '@/shared/labels'
import type { LetterStatus, LetterType } from '../types'

defineProps<{
  letterType: LetterType | 'ALL'
  status: LetterStatus | 'ALL'
  letterYear: string
  fullWidth?: boolean
}>()

const emit = defineEmits<{
  'update:letterType': [value: LetterType | 'ALL']
  'update:status': [value: LetterStatus | 'ALL']
  'update:letterYear': [value: string]
}>()

const letterTypes: readonly LetterType[] = [
  'PARENT_SUMMONS',
  'WARNING_LETTER',
  'STATEMENT_LETTER',
  'DISPENSATION',
  'ATTENDANCE_NOTICE',
]

const statuses: readonly LetterStatus[] = [
  'DRAFT',
  'ISSUED',
  'SIGNED_ARCHIVED',
  'VOID',
]

const yearOptions = computed(() => {
  const current = Number(todayWib().slice(0, 4)) || 2026
  return [current - 1, current, current + 1].map(String)
})
</script>

<template>
  <Select
    :model-value="letterType"
    @update:model-value="
      emit('update:letterType', $event as LetterType | 'ALL')
    "
  >
    <SelectTrigger :class="fullWidth ? 'w-full' : 'w-44'">
      <SelectValue placeholder="Semua Jenis" />
    </SelectTrigger>
    <SelectContent>
      <SelectItem value="ALL">Semua Jenis Surat</SelectItem>
      <SelectItem
        v-for="item in letterTypes"
        :key="item"
        :value="item"
      >
        {{ LETTER_TYPE_LABELS[item] }}
      </SelectItem>
    </SelectContent>
  </Select>

  <Select
    :model-value="status"
    @update:model-value="emit('update:status', $event as LetterStatus | 'ALL')"
  >
    <SelectTrigger :class="fullWidth ? 'w-full' : 'w-40'">
      <SelectValue placeholder="Semua Status" />
    </SelectTrigger>
    <SelectContent>
      <SelectItem value="ALL">Semua Status</SelectItem>
      <SelectItem
        v-for="item in statuses"
        :key="item"
        :value="item"
      >
        {{ LETTER_STATUS_LABELS[item] }}
      </SelectItem>
    </SelectContent>
  </Select>

  <Select
    :model-value="letterYear"
    @update:model-value="emit('update:letterYear', String($event))"
  >
    <SelectTrigger :class="fullWidth ? 'w-full' : 'w-32'">
      <SelectValue placeholder="Semua Tahun" />
    </SelectTrigger>
    <SelectContent>
      <SelectItem value="ALL">Semua Tahun</SelectItem>
      <SelectItem
        v-for="yr in yearOptions"
        :key="yr"
        :value="yr"
      >
        {{ yr }}
      </SelectItem>
    </SelectContent>
  </Select>
</template>
