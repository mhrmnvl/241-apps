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
import { BUDGET_PLAN_STATUS_LABELS } from '../../shared/config'
import type { AcademicYearRefItem, BudgetPlanStatus } from '../../shared/types'

defineProps<{
  academicYears: AcademicYearRefItem[]
  inline?: boolean
}>()

const academicYearId = defineModel<string>('academicYearId', { required: true })
const status = defineModel<'ALL' | BudgetPlanStatus>('status', {
  required: true,
})

const yearSelectId = useId()
const statusSelectId = useId()
</script>

<template>
  <FloatingLabelField
    label="Tahun Ajaran"
    :for="yearSelectId"
    :class="inline ? 'w-fit min-w-44' : undefined"
    floating
  >
    <Select
      v-model="academicYearId"
      data-testid="budget-filter-academic-year"
    >
      <SelectTrigger :id="yearSelectId">
        <SelectValue placeholder="Semua Tahun Ajaran" />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Tahun Ajaran</SelectItem>
        <SelectItem
          v-for="year in academicYears"
          :key="year.id"
          :value="year.id"
        >
          {{ year.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Status RAPBM"
    :for="statusSelectId"
    :class="inline ? 'w-fit min-w-36' : undefined"
    floating
  >
    <Select
      v-model="status"
      data-testid="budget-filter-status"
    >
      <SelectTrigger :id="statusSelectId">
        <SelectValue placeholder="Semua Status" />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Status</SelectItem>
        <SelectItem
          v-for="(label, key) in BUDGET_PLAN_STATUS_LABELS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
