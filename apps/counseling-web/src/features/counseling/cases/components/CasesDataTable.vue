<script setup lang="ts">
import { ref } from 'vue'
import { Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type { SemesterRef } from '@/features/counseling/references/types'
import CounselingFilterDialog from '@/shared/components/CounselingFilterDialog.vue'
import type { TableColumn } from '@/shared/table'
import type { CaseCategory, CaseItem, CaseStatus } from '../types'
import CasesFilterControls from './CasesFilterControls.vue'

defineProps<{
  columns: TableColumn<CaseItem>[]
  cases: CaseItem[]
  totalItems: number
  page: number
  pageSize: number
  sort: { id: string; desc: boolean } | null
  search: string
  category: CaseCategory | 'ALL'
  status: CaseStatus | 'ALL'
  semesterId: string
  semesters: readonly SemesterRef[]
  isLoading: boolean
}>()

const emit = defineEmits<{
  'update:page': [value: number]
  'update:pageSize': [value: number]
  'update:sort': [value: { id: string; desc: boolean } | null]
  'update:search': [value: string]
  'update:category': [value: CaseCategory | 'ALL']
  'update:status': [value: CaseStatus | 'ALL']
  'update:semesterId': [value: string]
  rowClick: [row: CaseItem]
  resetFilters: []
}>()

const filterOpen = ref(false)
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="cases"
    :total-items="totalItems"
    :page="page"
    :page-size="pageSize"
    :sort="sort"
    :is-loading="isLoading"
    item-label="kasus"
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
    @update:sort="emit('update:sort', $event)"
    @row-click="emit('rowClick', $event)"
  >
    <template #filters>
      <CasesFilterControls
        :category="category"
        :status="status"
        :semester-id="semesterId"
        :semesters="semesters"
        @update:category="emit('update:category', $event)"
        @update:status="emit('update:status', $event)"
        @update:semester-id="emit('update:semesterId', $event)"
      />
    </template>

    <template #header-right>
      <SearchInput
        :model-value="search"
        placeholder="Cari nomor, judul, santri..."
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
        placeholder="Cari nomor, judul, santri..."
        class="w-full"
        @update:model-value="emit('update:search', $event ?? '')"
      />
    </template>

    <template #empty>
      <DataTableEmpty message="Belum ada kasus konseling yang sesuai filter." />
    </template>
  </DataTable>

  <CounselingFilterDialog
    v-model:open="filterOpen"
    title="Filter Kasus Konseling"
    description="Saring kasus berdasarkan bidang, status, dan semester."
    @reset="emit('resetFilters')"
  >
    <CasesFilterControls
      :category="category"
      :status="status"
      :semester-id="semesterId"
      :semesters="semesters"
      full-width
      @update:category="emit('update:category', $event)"
      @update:status="emit('update:status', $event)"
      @update:semester-id="emit('update:semesterId', $event)"
    />
  </CounselingFilterDialog>
</template>
