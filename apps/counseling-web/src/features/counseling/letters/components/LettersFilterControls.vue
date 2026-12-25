<script setup lang="ts">
import { SelectFilter, filterOptions } from '@mts241alikhlash/ui'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { LETTER_STATUS_LABELS, LETTER_TYPE_LABELS } from '@/shared/labels'
import type { LetterStatus, LetterType } from '../types'

defineProps<{
  fullWidth?: boolean
}>()

const letterType = defineModel<LetterType | 'ALL'>('letterType', {
  required: true,
})
const status = defineModel<LetterStatus | 'ALL'>('status', { required: true })
const letterYear = defineModel<string>('letterYear', { required: true })

const typeOptions = filterOptions('Semua jenis surat', LETTER_TYPE_LABELS)
const statusOptions = filterOptions('Semua status', LETTER_STATUS_LABELS)
const yearOptions = computed(() => {
  const current = Number(todayWib().slice(0, 4))
  return [
    { value: 'ALL', label: 'Semua tahun' },
    ...[current - 1, current, current + 1].map((year) => ({
      value: String(year),
      label: String(year),
    })),
  ]
})
</script>

<template>
  <SelectFilter
    v-model="letterType"
    label="Jenis surat"
    :options="typeOptions"
    :class="fullWidth && 'w-full'"
  />

  <SelectFilter
    v-model="status"
    label="Status"
    :options="statusOptions"
    :class="fullWidth && 'w-full'"
  />

  <SelectFilter
    v-model="letterYear"
    label="Tahun"
    :options="yearOptions"
    :class="fullWidth && 'w-full'"
  />
</template>
