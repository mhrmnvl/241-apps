<script setup lang="ts">
import { SelectFilter, filterOptions } from '@mts241alikhlash/ui'
import { semesterFilterOptions } from '@/features/counseling/references/semesterFilterOptions'
import type { SemesterRef } from '@/features/counseling/references/types'
import { CASE_CATEGORY_LABELS, CASE_STATUS_LABELS } from '@/shared/labels'
import type { CaseCategory, CaseStatus } from '../types'

defineProps<{
  semesters: readonly SemesterRef[]
  fullWidth?: boolean
}>()

const category = defineModel<CaseCategory | 'ALL'>('category', {
  required: true,
})
const status = defineModel<CaseStatus | 'ALL'>('status', { required: true })
const semesterId = defineModel<string>('semesterId', { required: true })

const categoryOptions = filterOptions('Semua bidang', CASE_CATEGORY_LABELS)
const statusOptions = filterOptions('Semua status', CASE_STATUS_LABELS)
</script>

<template>
  <SelectFilter
    v-model="category"
    label="Bidang"
    :options="categoryOptions"
    :class="fullWidth && 'w-full'"
  />

  <SelectFilter
    v-model="status"
    label="Status"
    :options="statusOptions"
    :class="fullWidth && 'w-full'"
  />

  <SelectFilter
    v-model="semesterId"
    label="Semester"
    :options="semesterFilterOptions(semesters)"
    :class="fullWidth && 'w-full'"
  />
</template>
