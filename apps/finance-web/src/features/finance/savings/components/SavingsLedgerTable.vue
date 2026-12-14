<script setup lang="ts">
import { Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type {
  DateRangeValue,
  StudentSavingsTransactionItem,
  TableColumn,
} from '../../shared/types'
import type { SavingsLedgerSortState } from '../composables/useStudentSavingsDetail'
import SavingsLedgerFilterFields from './SavingsLedgerFilterFields.vue'

defineProps<{
  columns: TableColumn<StudentSavingsTransactionItem>[]
  transactions: StudentSavingsTransactionItem[]
  isFetching: boolean
  totalItems: number
  activeFiltersCount: number
}>()

const emit = defineEmits<{
  openFilter: []
  resetFilters: []
  rowClick: [row: StudentSavingsTransactionItem]
}>()

const page = defineModel<number>('page', { required: true })
const pageSize = defineModel<number>('pageSize', { required: true })
const sort = defineModel<SavingsLedgerSortState>('sort', { required: true })
const typeFilter = defineModel<'ALL' | StudentSavingsTransactionItem['type']>(
  'type',
  { required: true },
)
const statusFilter = defineModel<
  'ALL' | StudentSavingsTransactionItem['status']
>('status', { required: true })
const dateRange = defineModel<DateRangeValue>('dateRange', { required: true })
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="transactions"
    :is-loading="isFetching"
    :total-items="totalItems"
    :page="page"
    :page-size="pageSize"
    :sort="sort"
    item-label="mutasi tabungan"
    @update:page="page = $event"
    @update:page-size="pageSize = $event"
    @update:sort="sort = $event"
    @row-click="emit('rowClick', $event)"
  >
    <template #filters>
      <SavingsLedgerFilterFields
        v-model:type="typeFilter"
        v-model:status="statusFilter"
        v-model:date-range="dateRange"
        inline
      />
    </template>

    <template #mobile-filter>
      <Button
        type="button"
        variant="outline"
        class="relative shrink-0"
        data-testid="savings-ledger-mobile-filter"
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
          activeFiltersCount
            ? 'Tidak ada mutasi tabungan yang cocok dengan filter saat ini.'
            : 'Belum ada riwayat mutasi tabungan untuk santri ini.'
        "
      >
        <Button
          v-if="activeFiltersCount"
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
