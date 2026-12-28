<script setup lang="ts">
import { computed } from 'vue'
import type { TableColumn } from '@mts241alikhlash/ui'
import {
  activeFilter,
  DataTable,
  DataTableEmpty,
  SearchInput,
} from '@mts241alikhlash/ui'
import type { SemesterRef } from '@/features/counseling/references/types'
import {
  ACTIVITY_CATEGORY_LABELS,
  ACTIVITY_STATUS_LABELS,
} from '@/shared/labels'
import type { Activity, ActivityCategory, ActivityStatus } from '../types'
import ActivitiesFilterControls from './ActivitiesFilterControls.vue'

const props = defineProps<{
  columns: TableColumn<Activity>[]
  activities: Activity[]
  totalItems: number
  semesters: readonly SemesterRef[]
  isLoading: boolean
}>()

const emit = defineEmits<{
  rowClick: [row: Activity]
}>()

const page = defineModel<number>('page', { required: true })
const pageSize = defineModel<number>('pageSize', { required: true })
const sort = defineModel<{ id: string; desc: boolean } | null>('sort', {
  required: true,
})
const search = defineModel<string>('search', { required: true })
const category = defineModel<ActivityCategory | 'ALL'>('category', {
  required: true,
})
const semesterId = defineModel<string>('semesterId', { required: true })
const status = defineModel<ActivityStatus | 'ALL'>('status', { required: true })

const activeFilters = computed(() => [
  ...activeFilter('Kategori', category, ACTIVITY_CATEGORY_LABELS),
  ...activeFilter('Semester', semesterId, props.semesters),
  ...activeFilter('Status', status, ACTIVITY_STATUS_LABELS),
])
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="activities"
    :total-items="totalItems"
    :page="page"
    :page-size="pageSize"
    :sort="sort"
    :is-loading="isLoading"
    item-label="kegiatan"
    :active-filters="activeFilters"
    @update:page="page = $event"
    @update:page-size="pageSize = $event"
    @update:sort="sort = $event"
    @row-click="emit('rowClick', $event)"
  >
    <template #filters>
      <ActivitiesFilterControls
        v-model:category="category"
        v-model:semester-id="semesterId"
        v-model:status="status"
        :semesters="semesters"
      />
    </template>

    <template #search>
      <SearchInput
        v-model="search"
        label="Cari judul, lokasi, PIC"
      />
    </template>

    <template #empty>
      <DataTableEmpty message="Belum ada arsip kegiatan kesantrian." />
    </template>
  </DataTable>
</template>
