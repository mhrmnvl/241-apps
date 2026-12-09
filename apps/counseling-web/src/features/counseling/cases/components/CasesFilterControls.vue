<script setup lang="ts">
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import type { SemesterRef } from '@/features/counseling/references/types'
import { CASE_CATEGORY_LABELS, CASE_STATUS_LABELS } from '@/shared/labels'
import type { CaseCategory, CaseStatus } from '../types'

defineProps<{
  category: CaseCategory | 'ALL'
  status: CaseStatus | 'ALL'
  semesterId: string
  semesters: readonly SemesterRef[]
  fullWidth?: boolean
}>()

const emit = defineEmits<{
  'update:category': [value: CaseCategory | 'ALL']
  'update:status': [value: CaseStatus | 'ALL']
  'update:semesterId': [value: string]
}>()

const categoryOptions: readonly CaseCategory[] = [
  'PERSONAL',
  'SOCIAL',
  'LEARNING',
  'WORSHIP_MORAL',
  'DISCIPLINE',
  'CAREER',
]

const statusOptions: readonly CaseStatus[] = [
  'OPEN',
  'IN_PROGRESS',
  'MONITORING',
  'RESOLVED',
  'CLOSED',
]

function onCategoryChange(val: AcceptableValue) {
  if (
    val === 'ALL' ||
    (typeof val === 'string' && categoryOptions.includes(val as CaseCategory))
  ) {
    emit('update:category', val as CaseCategory | 'ALL')
  }
}

function onStatusChange(val: AcceptableValue) {
  if (
    val === 'ALL' ||
    (typeof val === 'string' && statusOptions.includes(val as CaseStatus))
  ) {
    emit('update:status', val as CaseStatus | 'ALL')
  }
}

function onSemesterChange(val: AcceptableValue) {
  if (typeof val === 'string') {
    emit('update:semesterId', val)
  }
}
</script>

<template>
  <Select
    :model-value="category"
    @update:model-value="onCategoryChange"
  >
    <SelectTrigger
      aria-label="Filter bidang kasus"
      :class="fullWidth ? 'w-full' : 'w-40'"
    >
      <SelectValue placeholder="Semua bidang" />
    </SelectTrigger>
    <SelectContent>
      <SelectItem value="ALL">Semua bidang</SelectItem>
      <SelectItem
        v-for="opt in categoryOptions"
        :key="opt"
        :value="opt"
      >
        {{ CASE_CATEGORY_LABELS[opt] }}
      </SelectItem>
    </SelectContent>
  </Select>

  <Select
    :model-value="status"
    @update:model-value="onStatusChange"
  >
    <SelectTrigger
      aria-label="Filter status kasus"
      :class="fullWidth ? 'w-full' : 'w-40'"
    >
      <SelectValue placeholder="Semua status" />
    </SelectTrigger>
    <SelectContent>
      <SelectItem value="ALL">Semua status</SelectItem>
      <SelectItem
        v-for="opt in statusOptions"
        :key="opt"
        :value="opt"
      >
        {{ CASE_STATUS_LABELS[opt] }}
      </SelectItem>
    </SelectContent>
  </Select>

  <Select
    :model-value="semesterId"
    @update:model-value="onSemesterChange"
  >
    <SelectTrigger
      aria-label="Filter semester"
      :class="fullWidth ? 'w-full' : 'w-44'"
    >
      <SelectValue placeholder="Semua semester" />
    </SelectTrigger>
    <SelectContent>
      <SelectItem value="ALL">Semua semester</SelectItem>
      <SelectItem
        v-for="sem in semesters"
        :key="sem.id"
        :value="sem.id"
      >
        {{ sem.name }}{{ sem.isActive ? ' (Aktif)' : '' }}
      </SelectItem>
    </SelectContent>
  </Select>
</template>
