<script setup lang="ts">
import { computed } from 'vue'
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import {
  activeDateRange,
  activeFilter,
  DataTable,
  DataTableEmpty,
} from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import type {
  DateRangeValue,
  MeSavingsMeta,
  StudentSavingsTransactionItem,
  TableColumn,
} from '@/features/finance/shared/types'
import {
  SAVINGS_TX_STATUS_LABELS,
  SAVINGS_TX_TYPE_LABELS,
} from '@/features/finance/shared/config'
import type { MySortState } from '../composables/useMyFinance'
import MySavingsFilterFields from './MySavingsFilterFields.vue'

defineProps<{
  columns: TableColumn<StudentSavingsTransactionItem>[]
  transactions: StudentSavingsTransactionItem[]
  meta: MeSavingsMeta | null
  totalItems: number
  isLoading: boolean
  isError: boolean
}>()

const page = defineModel<number>('page', { required: true })
const pageSize = defineModel<number>('pageSize', { required: true })
const sort = defineModel<MySortState>('sort', { required: true })
const typeFilter = defineModel<'ALL' | StudentSavingsTransactionItem['type']>(
  'typeFilter',
  { required: true },
)
const statusFilter = defineModel<
  'ALL' | StudentSavingsTransactionItem['status']
>('statusFilter', { required: true })
const dateRange = defineModel<DateRangeValue>('dateRange', { required: true })

const emit = defineEmits<{
  resetFilters: []
}>()

const activeFilters = computed(() => [
  ...activeFilter('Jenis', typeFilter, SAVINGS_TX_TYPE_LABELS),
  ...activeFilter('Status', statusFilter, SAVINGS_TX_STATUS_LABELS),
  ...activeDateRange('Tanggal', dateRange),
])
</script>

<template>
  <template v-if="!isError">
    <dl
      v-if="meta"
      class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
    >
      <div class="flex flex-col gap-0.5">
        <dt class="text-control text-muted-foreground">Status Rekening</dt>
        <dd>
          <Badge :variant="meta.isActive ? 'success' : 'secondary'">
            {{ meta.isActive ? 'Aktif' : 'Belum Aktif' }}
          </Badge>
        </dd>
      </div>
      <div class="flex flex-col gap-0.5">
        <dt class="text-control text-muted-foreground">Saldo Tabungan</dt>
        <dd class="font-semibold tabular-nums">
          {{ formatRupiah(meta.currentBalance) }}
        </dd>
      </div>
    </dl>

    <DataTable
      mobile="cards"
      :columns="columns"
      :data="transactions"
      :is-loading="isLoading"
      :total-items="totalItems"
      :page="page"
      :page-size="pageSize"
      :sort="sort"
      item-label="mutasi tabungan"
      :active-filters="activeFilters"
      @update:page="page = $event"
      @update:page-size="pageSize = $event"
      @update:sort="sort = $event"
    >
      <template #filters>
        <MySavingsFilterFields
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
              : 'Belum ada mutasi tabungan siswa.'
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
</template>
