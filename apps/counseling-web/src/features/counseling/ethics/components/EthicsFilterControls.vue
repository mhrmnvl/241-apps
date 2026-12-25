<script setup lang="ts">
import { SelectFilter, filterOptions } from '@mts241alikhlash/ui'
import { ETHICS_SEVERITY_LABELS } from '@/shared/labels'
import type { EthicsSeverity } from '../types'

defineProps<{
  fullWidth?: boolean
}>()

const severity = defineModel<EthicsSeverity | 'ALL'>('severity', {
  required: true,
})
const activeFilter = defineModel<'ALL' | 'ACTIVE' | 'INACTIVE'>(
  'activeFilter',
  { required: true },
)

const severityOptions = filterOptions('Semua tingkat', ETHICS_SEVERITY_LABELS)
const activeOptions = filterOptions('Semua status', {
  ACTIVE: 'Aktif',
  INACTIVE: 'Nonaktif',
})
</script>

<template>
  <SelectFilter
    v-model="severity"
    label="Tingkat"
    :options="severityOptions"
    :class="fullWidth && 'w-full'"
  />

  <SelectFilter
    v-model="activeFilter"
    label="Status"
    :options="activeOptions"
    :class="fullWidth && 'w-full'"
  />
</template>
