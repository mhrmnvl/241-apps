<script
  setup
  lang="ts"
  generic="TRow extends CashTransferItem | FundTransferItem"
>
import { computed, ref } from 'vue'
import { Filter, Plus } from '@lucide/vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import FinanceFilterDialog from '../../shared/components/FinanceFilterDialog.vue'
import type {
  CashAccountItem,
  CashTransferItem,
  DateRangeValue,
  FundItem,
  FundTransferItem,
  TableColumn,
} from '../../shared/types'
import type { TransferSortState } from '../composables/useTransfers'
import TransferFilterFields from './TransferFilterFields.vue'

defineProps<{
  title: string
  itemLabel: string
  emptyMessage: string
  errorTitle: string
  mobileFilterTestId: string
  addTestId: string
  columns: TableColumn<TRow>[]
  rows: TRow[]
  totalItems: number
  isLoading: boolean
  isError: boolean
  canRead: boolean
  noReadMessage: string
  canAdd: boolean
  cashAccounts: CashAccountItem[]
  funds: FundItem[]
}>()

const page = defineModel<number>('page', { required: true })
const pageSize = defineModel<number>('pageSize', { required: true })
const sort = defineModel<TransferSortState>('sort', { required: true })
const statusFilter = defineModel<'ALL' | 'POSTED' | 'VOIDED'>('statusFilter', {
  required: true,
})
const cashAccountFilter = defineModel<string>('cashAccountFilter', {
  required: true,
})
const fundFilter = defineModel<string>('fundFilter', { required: true })
const dateRange = defineModel<DateRangeValue>('dateRange', { required: true })

const emit = defineEmits<{ add: []; retry: [] }>()
const filterOpen = ref(false)

const activeFiltersCount = computed(() => {
  let count = 0
  if (statusFilter.value !== 'ALL') count += 1
  if (cashAccountFilter.value !== 'ALL') count += 1
  if (fundFilter.value !== 'ALL') count += 1
  if (dateRange.value.start || dateRange.value.end) count += 1
  return count
})

function resetFilters() {
  statusFilter.value = 'ALL'
  cashAccountFilter.value = 'ALL'
  fundFilter.value = 'ALL'
  dateRange.value = { start: '', end: '' }
}
</script>

<template>
  <div class="space-y-4">
    <div
      v-if="!canRead"
      class="space-y-3"
    >
      <div v-if="canAdd">
        <Button
          type="button"
          :data-testid="addTestId"
          @click="emit('add')"
        >
          <Plus aria-hidden="true" />
          Tambah
        </Button>
      </div>
      <Alert data-testid="transfer-no-read-alert">
        <AlertTitle>Akses daftar tidak tersedia</AlertTitle>
        <AlertDescription>{{ noReadMessage }}</AlertDescription>
      </Alert>
    </div>

    <Alert
      v-else-if="isError"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>{{ errorTitle }}</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Terjadi gangguan saat mengambil data {{ itemLabel }}.</span>
        <Button
          type="button"
          variant="outline"
          @click="emit('retry')"
        >
          Muat Ulang
        </Button>
      </AlertDescription>
    </Alert>

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="rows"
      :is-loading="isLoading"
      :total-items="totalItems"
      :page="page"
      :page-size="pageSize"
      :sort="sort"
      :item-label="itemLabel"
      @update:page="page = $event"
      @update:page-size="pageSize = $event"
      @update:sort="sort = $event"
    >
      <template #filters>
        <TransferFilterFields
          v-model:status="statusFilter"
          v-model:cash-account-id="cashAccountFilter"
          v-model:fund-id="fundFilter"
          v-model:date-range="dateRange"
          :cash-accounts="cashAccounts"
          :funds="funds"
          inline
        />
      </template>

      <template #header-left>
        <Button
          v-if="canAdd"
          type="button"
          :data-testid="addTestId"
          @click="emit('add')"
        >
          <Plus aria-hidden="true" />
          Tambah
        </Button>
      </template>

      <template #mobile-filter>
        <Button
          type="button"
          variant="outline"
          class="relative shrink-0"
          :data-testid="mobileFilterTestId"
          @click="filterOpen = true"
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
            @click="resetFilters"
          >
            Atur Ulang Filter ({{ activeFiltersCount }})
          </Button>
        </div>
      </template>

      <template #empty>
        <DataTableEmpty
          :message="
            activeFiltersCount
              ? 'Tidak ada catatan transfer yang cocok dengan filter.'
              : emptyMessage
          "
        >
          <Button
            v-if="activeFiltersCount"
            type="button"
            variant="outline"
            @click="resetFilters"
          >
            Atur Ulang Filter
          </Button>
        </DataTableEmpty>
      </template>
    </DataTable>

    <FinanceFilterDialog
      v-model:open="filterOpen"
      :title="`Filter ${title}`"
      :description="`Saring daftar ${itemLabel} berdasarkan status, akun kas, pos dana, dan tanggal.`"
      @reset="resetFilters"
    >
      <TransferFilterFields
        v-model:status="statusFilter"
        v-model:cash-account-id="cashAccountFilter"
        v-model:fund-id="fundFilter"
        v-model:date-range="dateRange"
        :cash-accounts="cashAccounts"
        :funds="funds"
      />
    </FinanceFilterDialog>
  </div>
</template>
