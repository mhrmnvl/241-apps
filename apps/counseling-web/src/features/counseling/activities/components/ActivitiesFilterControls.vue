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
import {
  ACTIVITY_CATEGORY_LABELS,
  ACTIVITY_STATUS_LABELS,
} from '@/shared/labels'
import type { ActivityCategory, ActivityStatus } from '../types'

defineProps<{
  category: ActivityCategory | 'ALL'
  semesterId: string
  status: ActivityStatus | 'ALL'
  semesters: readonly SemesterRef[]
  fullWidth?: boolean
}>()

const emit = defineEmits<{
  'update:category': [value: ActivityCategory | 'ALL']
  'update:semesterId': [value: string]
  'update:status': [value: ActivityStatus | 'ALL']
}>()

const categoryOptions: readonly ActivityCategory[] = [
  'LDKS',
  'MABIT',
  'MATSAMA',
  'TAHFIDZ',
  'COMPETITION',
  'SOCIAL',
  'OTHER',
]

const statusOptions: readonly ActivityStatus[] = [
  'PLANNED',
  'ONGOING',
  'COMPLETED',
  'ARCHIVED',
]

function onCategoryChange(val: AcceptableValue) {
  if (
    val === 'ALL' ||
    val === 'LDKS' ||
    val === 'MABIT' ||
    val === 'MATSAMA' ||
    val === 'TAHFIDZ' ||
    val === 'COMPETITION' ||
    val === 'SOCIAL' ||
    val === 'OTHER'
  ) {
    emit('update:category', val)
  }
}

function onStatusChange(val: AcceptableValue) {
  if (
    val === 'ALL' ||
    val === 'PLANNED' ||
    val === 'ONGOING' ||
    val === 'COMPLETED' ||
    val === 'ARCHIVED'
  ) {
    emit('update:status', val)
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
      aria-label="Filter kategori kegiatan"
      :class="fullWidth ? 'w-full' : 'w-40'"
    >
      <SelectValue placeholder="Semua kategori" />
    </SelectTrigger>
    <SelectContent>
      <SelectItem value="ALL">Semua kategori</SelectItem>
      <SelectItem
        v-for="opt in categoryOptions"
        :key="opt"
        :value="opt"
      >
        {{ ACTIVITY_CATEGORY_LABELS[opt] }}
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

  <Select
    :model-value="status"
    @update:model-value="onStatusChange"
  >
    <SelectTrigger
      aria-label="Filter status kegiatan"
      :class="fullWidth ? 'w-full' : 'w-36'"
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
        {{ ACTIVITY_STATUS_LABELS[opt] }}
      </SelectItem>
    </SelectContent>
  </Select>
</template>
