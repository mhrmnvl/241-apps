<script setup lang="ts">
import { Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type { SavingsRecapItem, TableColumn } from '../../shared/types'
import SavingsRecapFilterFields from './SavingsRecapFilterFields.vue'

defineProps<{
  columns: TableColumn<SavingsRecapItem>[]
  items: SavingsRecapItem[]
  isFetching: boolean
  activeFiltersCount: number
}>()

const page = defineModel<number>('page', { required: true })
const pageSize = defineModel<number>('pageSize', { required: true })
const asOfDate = defineModel<string>('asOfDate', { required: true })
const activeStatusFilter = defineModel<'ALL' | 'ACTIVE' | 'INACTIVE'>(
  'activeStatusFilter',
  { required: true },
)
const search = defineModel<string>('search', { required: true })

const emit = defineEmits<{
  openFilter: []
  resetFilters: []
  rowClick: [item: SavingsRecapItem]
}>()
</script>

<template>
  <DataTable
    class="no-print"
    mobile="cards"
    :columns="columns"
    :data="items"
    :is-loading="isFetching"
    :page="page"
    :page-size="pageSize"
    item-label="rekening tabungan"
    @update:page="page = $event"
    @update:page-size="pageSize = $event"
    @row-click="emit('rowClick', $event)"
  >
    <template #filters>
      <SavingsRecapFilterFields
        v-model:as-of-date="asOfDate"
        v-model:active-status="activeStatusFilter"
        inline
      />
    </template>

    <template #header-right>
      <SearchInput
        v-model="search"
        class="sm:w-44"
        label="Cari nama atau NIS santri"
      />
    </template>

    <template #mobile-filter>
      <Button
        type="button"
        variant="outline"
        class="relative shrink-0"
        data-testid="savings-recap-mobile-filter"
        @click="emit('openFilter')"
      >
        <Filter aria-hidden="true" />
        Filter
        <span
          v-if="activeFiltersCount"
          class="absolute -top-1.5 -right-1.5 flex size-4 items-center justify-center rounded-full bg-primary text-xs text-primary-foreground"
        >
          {{ activeFiltersCount }}
        </span>
      </Button>
    </template>

    <template #mobile-toolbar>
      <SearchInput
        v-model="search"
        class="w-full"
        label="Cari nama atau NIS santri"
      />
    </template>

    <template #mobile-chips>
      <div
        v-if="activeFiltersCount"
        class="flex flex-wrap gap-2"
      >
        <Button
          type="button"
          variant="outline"
          @click="emit('resetFilters')"
        >
          Atur Ulang Filter ({{ activeFiltersCount }})
        </Button>
      </div>
    </template>

    <template #empty>
      <DataTableEmpty
        :message="
          activeFiltersCount || search
            ? 'Tidak ada rekening tabungan yang cocok dengan filter saat ini.'
            : 'Belum ada data rekening tabungan santri per tanggal yang dipilih.'
        "
      >
        <Button
          v-if="activeFiltersCount || search"
          type="button"
          variant="outline"
          @click="emit('resetFilters')"
        >
          Atur Ulang Filter
        </Button>
      </DataTableEmpty>
    </template>
  </DataTable>
</template>
