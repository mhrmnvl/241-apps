<script setup lang="ts">
import { computed } from 'vue'
import type { TableColumn } from '@mts241alikhlash/ui'
import {
  activeFilter,
  DataTable,
  DataTableEmpty,
  SearchInput,
} from '@mts241alikhlash/ui'
import { LETTER_STATUS_LABELS, LETTER_TYPE_LABELS } from '@/shared/labels'
import type { LetterStatus, LetterSummary, LetterType } from '../types'
import LettersFilterControls from './LettersFilterControls.vue'

defineProps<{
  columns: TableColumn<LetterSummary>[]
  letters: LetterSummary[]
  totalItems: number
  isLoading: boolean
}>()

const emit = defineEmits<{
  rowClick: [row: LetterSummary]
}>()

const page = defineModel<number>('page', { required: true })
const pageSize = defineModel<number>('pageSize', { required: true })
const sort = defineModel<{ id: string; desc: boolean } | null>('sort', {
  required: true,
})
const search = defineModel<string>('search', { required: true })
const letterType = defineModel<LetterType | 'ALL'>('letterType', {
  required: true,
})
const status = defineModel<LetterStatus | 'ALL'>('status', { required: true })
const letterYear = defineModel<string>('letterYear', { required: true })

const activeFilters = computed(() => [
  ...activeFilter('Jenis surat', letterType, LETTER_TYPE_LABELS),
  ...activeFilter('Status', status, LETTER_STATUS_LABELS),
  ...activeFilter('Tahun', letterYear, (year) => year),
])
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="letters"
    :total-items="totalItems"
    :page="page"
    :page-size="pageSize"
    :sort="sort"
    :is-loading="isLoading"
    item-label="surat"
    :active-filters="activeFilters"
    @update:page="page = $event"
    @update:page-size="pageSize = $event"
    @update:sort="sort = $event"
    @row-click="emit('rowClick', $event)"
  >
    <template #filters>
      <LettersFilterControls
        v-model:letter-type="letterType"
        v-model:status="status"
        v-model:letter-year="letterYear"
      />
    </template>

    <template #search>
      <SearchInput
        v-model="search"
        label="Cari nomor, perihal, siswa"
      />
    </template>

    <template #empty>
      <DataTableEmpty message="Belum ada surat internal tercatat." />
    </template>
  </DataTable>
</template>
