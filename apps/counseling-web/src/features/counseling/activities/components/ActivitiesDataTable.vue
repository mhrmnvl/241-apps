<script setup lang="ts">
import { ref } from 'vue'
import { Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type { SemesterRef } from '@/features/counseling/references/types'
import CounselingFilterDialog from '@/shared/components/CounselingFilterDialog.vue'
import type { TableColumn } from '@/shared/table'
import type { Activity, ActivityCategory, ActivityStatus } from '../types'
import ActivitiesFilterControls from './ActivitiesFilterControls.vue'

defineProps<{
  columns: TableColumn<Activity>[]
  activities: Activity[]
  totalItems: number
  page: number
  pageSize: number
  sort: { id: string; desc: boolean } | null
  search: string
  category: ActivityCategory | 'ALL'
  semesterId: string
  status: ActivityStatus | 'ALL'
  semesters: readonly SemesterRef[]
  isLoading: boolean
}>()

const emit = defineEmits<{
  'update:page': [value: number]
  'update:pageSize': [value: number]
  'update:sort': [value: { id: string; desc: boolean } | null]
  'update:search': [value: string]
  'update:category': [value: ActivityCategory | 'ALL']
  'update:semesterId': [value: string]
  'update:status': [value: ActivityStatus | 'ALL']
  rowClick: [row: Activity]
  resetFilters: []
}>()

const filterOpen = ref(false)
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
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
    @update:sort="emit('update:sort', $event)"
    @row-click="emit('rowClick', $event)"
  >
    <template #filters>
      <ActivitiesFilterControls
        :category="category"
        :semester-id="semesterId"
        :status="status"
        :semesters="semesters"
        @update:category="emit('update:category', $event)"
        @update:semester-id="emit('update:semesterId', $event)"
        @update:status="emit('update:status', $event)"
      />
    </template>

    <template #header-right>
      <SearchInput
        :model-value="search"
        placeholder="Cari judul, lokasi, PIC..."
        class="w-48"
        @update:model-value="emit('update:search', $event ?? '')"
      />
    </template>

    <template #mobile-filter>
      <Button
        type="button"
        variant="outline"
        class="shrink-0"
        @click="filterOpen = true"
      >
        <Filter aria-hidden="true" />
        Filter
      </Button>
    </template>

    <template #mobile-toolbar>
      <SearchInput
        :model-value="search"
        placeholder="Cari judul, lokasi, PIC..."
        class="w-full"
        @update:model-value="emit('update:search', $event ?? '')"
      />
    </template>

    <template #empty>
      <DataTableEmpty message="Belum ada arsip kegiatan kesantrian." />
    </template>
  </DataTable>

  <CounselingFilterDialog
    v-model:open="filterOpen"
    title="Filter Arsip Kegiatan"
    description="Saring kegiatan berdasarkan kategori, semester, dan status."
    @reset="emit('resetFilters')"
  >
    <ActivitiesFilterControls
      :category="category"
      :semester-id="semesterId"
      :status="status"
      :semesters="semesters"
      full-width
      @update:category="emit('update:category', $event)"
      @update:semester-id="emit('update:semesterId', $event)"
      @update:status="emit('update:status', $event)"
    />
  </CounselingFilterDialog>
</template>
