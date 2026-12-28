<script setup lang="ts">
import { computed } from 'vue'
import {
  activeDateRange,
  activeFilter,
  DataTable,
  DataTableEmpty,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type {
  DateRangeValue,
  StudentSavingsTransactionItem,
  TableColumn,
} from '../../shared/types'
import type { SavingsLedgerSortState } from '../composables/useStudentSavingsDetail'
import SavingsLedgerFilterFields from './SavingsLedgerFilterFields.vue'
import {
  SAVINGS_TX_STATUS_LABELS,
  SAVINGS_TX_TYPE_LABELS,
} from '../../shared/config'

defineProps<{
  columns: TableColumn<StudentSavingsTransactionItem>[]
  transactions: StudentSavingsTransactionItem[]
  isFetching: boolean
  totalItems: number
}>()

const emit = defineEmits<{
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

const activeFilters = computed(() => [
  ...activeFilter('Jenis', typeFilter, SAVINGS_TX_TYPE_LABELS),
  ...activeFilter('Status', statusFilter, SAVINGS_TX_STATUS_LABELS),
  ...activeDateRange('Tanggal', dateRange),
])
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
    :active-filters="activeFilters"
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
      />
    </template>

    <template #empty>
      <DataTableEmpty
        :message="
          activeFilters.length
            ? 'Tidak ada mutasi tabungan yang cocok dengan filter saat ini.'
            : 'Belum ada riwayat mutasi tabungan untuk siswa ini.'
        "
      >
        <Button
          v-if="activeFilters.length"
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
