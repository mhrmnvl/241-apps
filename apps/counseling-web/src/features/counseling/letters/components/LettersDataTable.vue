<script setup lang="ts">
import { ref } from 'vue'
import { Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import CounselingFilterDialog from '@/shared/components/CounselingFilterDialog.vue'
import type { TableColumn } from '@/shared/table'
import type { LetterStatus, LetterSummary, LetterType } from '../types'
import LettersFilterControls from './LettersFilterControls.vue'

defineProps<{
  columns: TableColumn<LetterSummary>[]
  letters: LetterSummary[]
  totalItems: number
  page: number
  pageSize: number
  sort: { id: string; desc: boolean } | null
  search: string
  letterType: LetterType | 'ALL'
  status: LetterStatus | 'ALL'
  letterYear: string
  isLoading: boolean
}>()

const emit = defineEmits<{
  'update:page': [value: number]
  'update:pageSize': [value: number]
  'update:sort': [value: { id: string; desc: boolean } | null]
  'update:search': [value: string]
  'update:letterType': [value: LetterType | 'ALL']
  'update:status': [value: LetterStatus | 'ALL']
  'update:letterYear': [value: string]
  rowClick: [row: LetterSummary]
  resetFilters: []
}>()

const filterOpen = ref(false)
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
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
    @update:sort="emit('update:sort', $event)"
    @row-click="emit('rowClick', $event)"
  >
    <template #filters>
      <LettersFilterControls
        :letter-type="letterType"
        :status="status"
        :letter-year="letterYear"
        @update:letter-type="emit('update:letterType', $event)"
        @update:status="emit('update:status', $event)"
        @update:letter-year="emit('update:letterYear', $event)"
      />
    </template>

    <template #header-right>
      <SearchInput
        :model-value="search"
        placeholder="Cari nomor, perihal, santri..."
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
        placeholder="Cari nomor, perihal, santri..."
        class="w-full"
        @update:model-value="emit('update:search', $event ?? '')"
      />
    </template>

    <template #empty>
      <DataTableEmpty message="Belum ada surat internal tercatat." />
    </template>
  </DataTable>

  <CounselingFilterDialog
    v-model:open="filterOpen"
    title="Filter Surat Internal"
    description="Saring daftar surat berdasarkan jenis, status, dan tahun."
    @reset="emit('resetFilters')"
  >
    <LettersFilterControls
      :letter-type="letterType"
      :status="status"
      :letter-year="letterYear"
      full-width
      @update:letter-type="emit('update:letterType', $event)"
      @update:status="emit('update:status', $event)"
      @update:letter-year="emit('update:letterYear', $event)"
    />
  </CounselingFilterDialog>
</template>
