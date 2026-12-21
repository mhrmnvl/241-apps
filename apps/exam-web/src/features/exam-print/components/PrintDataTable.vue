<script setup lang="ts" generic="T extends object">
import {
  DataTable,
  DataTableEmpty,
  SearchInput,
  type DataTableColumnDef,
} from '@mts241alikhlash/ui'

defineProps<{
  columns: DataTableColumnDef<T>[]
  data: T[]
  page: number
  pageSize: number
  loading: boolean
  itemLabel: string
  hidePagination?: boolean
  showSearch?: boolean
  search?: string
  searchLabel?: string
  emptyMessage: string
}>()

const emit = defineEmits<{
  rowClick: [row: T]
  'update:page': [page: number]
  'update:pageSize': [size: number]
  'update:search': [value: string]
}>()

function changePageSize(size: number) {
  emit('update:pageSize', size)
  emit('update:page', 1)
}
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="data"
    :page="page"
    :page-size="pageSize"
    :is-loading="loading"
    :item-label="itemLabel"
    :hide-pagination="hidePagination ?? data.length <= 50"
    @row-click="emit('rowClick', $event)"
    @update:page="emit('update:page', $event)"
    @update:page-size="changePageSize"
  >
    <template
      v-if="$slots.filters"
      #filters
    >
      <slot name="filters" />
    </template>
    <template
      v-if="showSearch"
      #header-right
    >
      <SearchInput
        :model-value="search ?? ''"
        class="sm:w-48"
        :label="searchLabel ?? 'Cari'"
        @update:model-value="emit('update:search', $event ?? '')"
      />
    </template>
    <template
      v-if="showSearch"
      #mobile-toolbar
    >
      <SearchInput
        :model-value="search ?? ''"
        :label="searchLabel ?? 'Cari'"
        class="w-full"
        @update:model-value="emit('update:search', $event ?? '')"
      />
    </template>
    <template #empty>
      <DataTableEmpty :message="emptyMessage" />
    </template>
  </DataTable>
</template>
