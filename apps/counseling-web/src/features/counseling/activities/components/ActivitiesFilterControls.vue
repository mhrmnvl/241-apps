<script setup lang="ts">
import { SelectFilter, filterOptions } from '@mts241alikhlash/ui'
import { semesterFilterOptions } from '@/features/counseling/references/semesterFilterOptions'
import type { SemesterRef } from '@/features/counseling/references/types'
import {
  ACTIVITY_CATEGORY_LABELS,
  ACTIVITY_STATUS_LABELS,
} from '@/shared/labels'
import type { ActivityCategory, ActivityStatus } from '../types'

defineProps<{
  semesters: readonly SemesterRef[]
  fullWidth?: boolean
}>()

const category = defineModel<ActivityCategory | 'ALL'>('category', {
  required: true,
})
const semesterId = defineModel<string>('semesterId', { required: true })
const status = defineModel<ActivityStatus | 'ALL'>('status', { required: true })

const categoryOptions = filterOptions(
  'Semua kategori',
  ACTIVITY_CATEGORY_LABELS,
)
const statusOptions = filterOptions('Semua status', ACTIVITY_STATUS_LABELS)
</script>

<template>
  <SelectFilter
    v-model="category"
    label="Kategori"
    :options="categoryOptions"
    :class="fullWidth && 'w-full'"
  />

  <SelectFilter
    v-model="semesterId"
    label="Semester"
    :options="semesterFilterOptions(semesters)"
    :class="fullWidth && 'w-full'"
  />

  <SelectFilter
    v-model="status"
    label="Status"
    :options="statusOptions"
    :class="fullWidth && 'w-full'"
  />
</template>
