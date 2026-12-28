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
import { CASE_CATEGORY_LABELS, CASE_STATUS_LABELS } from '@/shared/labels'
import type { CaseCategory, CaseItem, CaseStatus } from '../types'
import CasesFilterControls from './CasesFilterControls.vue'

const props = defineProps<{
  columns: TableColumn<CaseItem>[]
  cases: CaseItem[]
  totalItems: number
  semesters: readonly SemesterRef[]
  isLoading: boolean
}>()

const emit = defineEmits<{
  rowClick: [row: CaseItem]
}>()

const page = defineModel<number>('page', { required: true })
const pageSize = defineModel<number>('pageSize', { required: true })
const sort = defineModel<{ id: string; desc: boolean } | null>('sort', {
  required: true,
})
const search = defineModel<string>('search', { required: true })
const category = defineModel<CaseCategory | 'ALL'>('category', {
  required: true,
})
const status = defineModel<CaseStatus | 'ALL'>('status', { required: true })
const semesterId = defineModel<string>('semesterId', { required: true })

const activeFilters = computed(() => [
  ...activeFilter('Bidang', category, CASE_CATEGORY_LABELS),
  ...activeFilter('Status', status, CASE_STATUS_LABELS),
  ...activeFilter('Semester', semesterId, props.semesters),
])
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
    :active-filters="activeFilters"
    @update:page="page = $event"
    @update:page-size="pageSize = $event"
    @update:sort="sort = $event"
    @row-click="emit('rowClick', $event)"
  >
    <template #filters>
      <CasesFilterControls
        v-model:category="category"
        v-model:status="status"
        v-model:semester-id="semesterId"
        :semesters="semesters"
      />
    </template>

    <template #search>
      <SearchInput
        v-model="search"
        label="Cari nomor, judul, siswa"
      />
    </template>

    <template #empty>
      <DataTableEmpty message="Belum ada kasus konseling yang sesuai filter." />
    </template>
  </DataTable>
</template>
