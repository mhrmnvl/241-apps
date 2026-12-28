<script setup lang="ts">
import {
  DataTable,
  DataTableEmpty,
  FilterButton,
  SearchInput,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type {
  CashTransactionItem,
  DateRangeValue,
  FundItem,
  TableColumn,
} from '../../shared/types'
import type { TransactionSortState } from '../composables/useTransactions'
import ApprovalFilterFields from './ApprovalFilterFields.vue'

defineProps<{
  columns: TableColumn<CashTransactionItem>[]
  items: CashTransactionItem[]
  isPending: boolean
  totalItems: number
  funds: FundItem[]
  activeFiltersCount: number
}>()

const page = defineModel<number>('page', { required: true })
const pageSize = defineModel<number>('pageSize', { required: true })
const sort = defineModel<TransactionSortState>('sort', { required: true })
const fundFilter = defineModel<string>('fundFilter', { required: true })
const dateRange = defineModel<DateRangeValue>('dateRange', { required: true })
const search = defineModel<string>('search', { required: true })

const emit = defineEmits<{
  rowClick: [tx: CashTransactionItem]
  openFilter: []
  resetFilters: []
}>()
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="items"
    :is-loading="isPending"
    :total-items="totalItems"
    :page="page"
    :page-size="pageSize"
    :sort="sort"
    item-label="pengajuan"
    @update:page="page = $event"
    @update:page-size="pageSize = $event"
    @update:sort="sort = $event"
    @row-click="emit('rowClick', $event)"
  >
    <template #filters>
      <ApprovalFilterFields
        v-model:fund-id="fundFilter"
        v-model:date-range="dateRange"
        :funds="funds"
        inline
      />
    </template>

    <template #search>
      <SearchInput
        v-model="search"
        label="Cari nomor bukti atau uraian"
      />
    </template>

    <template #mobile-filter>
      <FilterButton
        :count="activeFiltersCount"
        data-testid="approvals-mobile-filter"
        @click="emit('openFilter')"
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
            ? 'Tidak ada pengajuan yang cocok dengan filter.'
            : 'Tidak ada pengajuan pengeluaran yang menunggu persetujuan.'
        "
      />
    </template>
  </DataTable>
</template>
