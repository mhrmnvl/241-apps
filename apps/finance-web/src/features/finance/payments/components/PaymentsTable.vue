<script setup lang="ts">
import { Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type {
  ApplicantRefItem,
  CashAccountItem,
  DateRangeValue,
  GradeRefItem,
  StudentPaymentItem,
  StudentRefItem,
  TableColumn,
} from '../../shared/types'
import type { PaymentSortState } from '../composables/usePayments'
import PaymentFilterFields from './PaymentFilterFields.vue'

defineProps<{
  columns: TableColumn<StudentPaymentItem>[]
  payments: StudentPaymentItem[]
  isPending: boolean
  totalItems: number
  cashAccounts: CashAccountItem[]
  grades: GradeRefItem[]
  students: StudentRefItem[]
  applicants: ApplicantRefItem[]
  activeFiltersCount: number
}>()

const emit = defineEmits<{
  openFilter: []
  resetFilters: []
  rowClick: [row: StudentPaymentItem]
}>()

const page = defineModel<number>('page', { required: true })
const pageSize = defineModel<number>('pageSize', { required: true })
const sort = defineModel<PaymentSortState>('sort', { required: true })
const payerFilter = defineModel<string>('payerFilter', { required: true })
const gradeFilter = defineModel<string>('gradeFilter', { required: true })
const cashAccountFilter = defineModel<string>('cashAccountFilter', {
  required: true,
})
const statusFilter = defineModel<'ALL' | StudentPaymentItem['status']>(
  'statusFilter',
  { required: true },
)
const dateRange = defineModel<DateRangeValue>('dateRange', { required: true })
const search = defineModel<string>('search', { required: true })
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="payments"
    :is-loading="isPending"
    :total-items="totalItems"
    :page="page"
    :page-size="pageSize"
    :sort="sort"
    item-label="pembayaran"
    @update:page="page = $event"
    @update:page-size="pageSize = $event"
    @update:sort="sort = $event"
    @row-click="emit('rowClick', $event)"
  >
    <template #filters>
      <PaymentFilterFields
        v-model:payer-user-id="payerFilter"
        v-model:grade-id="gradeFilter"
        v-model:cash-account-id="cashAccountFilter"
        v-model:status="statusFilter"
        v-model:date-range="dateRange"
        :cash-accounts="cashAccounts"
        :grades="grades"
        :students="students"
        :applicants="applicants"
        inline
      />
    </template>

    <template #header-right>
      <SearchInput
        v-model="search"
        class="sm:w-44"
        label="Cari kuitansi, nama, atau NIS"
      />
    </template>

    <template #mobile-filter>
      <Button
        type="button"
        variant="outline"
        class="relative shrink-0"
        data-testid="payments-mobile-filter"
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
        label="Cari kuitansi, nama, atau NIS"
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
          activeFiltersCount
            ? 'Tidak ada pembayaran yang cocok dengan filter saat ini.'
            : 'Belum ada pembayaran loket yang dicatat.'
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
