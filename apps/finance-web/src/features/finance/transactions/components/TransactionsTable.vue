<script setup lang="ts">
import { computed } from 'vue'
import {
  activeDateRange,
  activeFilter,
  DataTable,
  DataTableEmpty,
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
import TransactionFilterFields from './TransactionFilterFields.vue'
import {
  CASH_TRANSACTION_STATUS_LABELS,
  CATEGORY_DIRECTION_LABELS,
} from '../../shared/config'

const props = defineProps<{
  columns: TableColumn<CashTransactionItem>[]
  transactions: CashTransactionItem[]
  isPending: boolean
  totalItems: number
  funds: FundItem[]
}>()

const page = defineModel<number>('page', { required: true })
const pageSize = defineModel<number>('pageSize', { required: true })
const sort = defineModel<TransactionSortState>('sort', { required: true })
const directionFilter = defineModel<'ALL' | CashTransactionItem['direction']>(
  'directionFilter',
  { required: true },
)
const statusFilter = defineModel<'ALL' | CashTransactionItem['status']>(
  'statusFilter',
  { required: true },
)
const fundFilter = defineModel<string>('fundFilter', { required: true })
const dateRange = defineModel<DateRangeValue>('dateRange', { required: true })
const search = defineModel<string>('search', { required: true })

const emit = defineEmits<{
  rowClick: [tx: CashTransactionItem]
  resetFilters: []
}>()

const activeFilters = computed(() => [
  ...activeFilter('Arah', directionFilter, CATEGORY_DIRECTION_LABELS),
  ...activeFilter('Status', statusFilter, CASH_TRANSACTION_STATUS_LABELS),
  ...activeFilter('Pos Dana', fundFilter, props.funds),
  ...activeDateRange('Tanggal', dateRange),
])
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="transactions"
    :is-loading="isPending"
    :total-items="totalItems"
    :page="page"
    :page-size="pageSize"
    :sort="sort"
    item-label="transaksi kas"
    :active-filters="activeFilters"
    @update:page="page = $event"
    @update:page-size="pageSize = $event"
    @update:sort="sort = $event"
    @row-click="emit('rowClick', $event)"
  >
    <template #filters>
      <TransactionFilterFields
        v-model:direction="directionFilter"
        v-model:status="statusFilter"
        v-model:fund-id="fundFilter"
        v-model:date-range="dateRange"
        :funds="funds"
      />
    </template>

    <template #search>
      <SearchInput
        v-model="search"
        label="Cari nomor bukti atau uraian"
      />
    </template>

    <template #empty>
      <DataTableEmpty
        :message="
          activeFilters.length || search
            ? 'Tidak ada transaksi kas yang cocok dengan filter saat ini.'
            : 'Belum ada transaksi kas harian. Gunakan tombol Tambah untuk mencatat pemasukan atau pengeluaran.'
        "
      >
        <Button
          v-if="activeFilters.length || search"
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
