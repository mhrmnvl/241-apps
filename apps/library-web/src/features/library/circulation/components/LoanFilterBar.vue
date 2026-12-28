<script setup lang="ts">
import { SelectFilter, filterOptions } from '@mts241alikhlash/ui'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { Label } from '@mts241alikhlash/ui/label'
import { useId } from 'vue'
import { BORROWER_TYPE_LABELS, LOAN_STATUS_LABELS } from '@/shared/labels'
import type { BorrowerType, LoanStatus } from '../types'

defineProps<{
  fullWidth?: boolean
}>()

const status = defineModel<LoanStatus | 'ALL'>('status', { required: true })
const borrowerType = defineModel<BorrowerType | 'ALL'>('borrowerType', {
  required: true,
})
const overdueOnly = defineModel<boolean>('overdueOnly', { required: true })

const overdueId = useId()
const statusOptions = filterOptions('Semua status', LOAN_STATUS_LABELS)
const typeOptions = filterOptions('Semua tipe', BORROWER_TYPE_LABELS)
</script>

<template>
  <SelectFilter
    v-model="status"
    label="Status"
    :options="statusOptions"
    :class="fullWidth && 'w-full'"
  />

  <SelectFilter
    v-model="borrowerType"
    label="Peminjam"
    :options="typeOptions"
    :class="fullWidth && 'w-full'"
  />

  <div
    class="flex h-[var(--control-h-md)] items-center gap-2 rounded-r-md border border-input px-2 max-md:rounded-l-md"
  >
    <Checkbox
      :id="overdueId"
      v-model="overdueOnly"
    />
    <Label :for="overdueId">Terlambat saja</Label>
  </div>
</template>
