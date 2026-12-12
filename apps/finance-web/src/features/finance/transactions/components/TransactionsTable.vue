<script setup lang="ts">
import { Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type {
  CashTransactionItem,
  DateRangeValue,
  FundItem,
  TableColumn,
} from '../../shared/types'
import type { TransactionSortState } from '../composables/useTransactions'
import TransactionFilterFields from './TransactionFilterFields.vue'

defineProps<{
  columns: TableColumn<CashTransactionItem>[]
  transactions: CashTransactionItem[]
  isPending: boolean
  totalItems: number
  funds: FundItem[]
  activeFiltersCount: number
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
  openFilter: []
  resetFilters: []
}>()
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
        inline
      />
    </template>

    <template #header-right>
      <SearchInput
        v-model="search"
        class="sm:w-44"
        label="Cari nomor bukti atau uraian"
      />
    </template>

    <template #mobile-filter>
      <Button
        type="button"
        variant="outline"
        class="relative shrink-0"
        data-testid="transactions-mobile-filter"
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
        label="Cari nomor bukti atau uraian"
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
            ? 'Tidak ada transaksi kas yang cocok dengan filter saat ini.'
            : 'Belum ada transaksi kas harian. Gunakan tombol Tambah untuk mencatat pemasukan atau pengeluaran.'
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
