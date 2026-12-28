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
import { PAYMENT_STATUS_LABELS } from '../../shared/config'

const props = defineProps<{
  columns: TableColumn<StudentPaymentItem>[]
  payments: StudentPaymentItem[]
  isPending: boolean
  totalItems: number
  cashAccounts: CashAccountItem[]
  grades: GradeRefItem[]
  students: StudentRefItem[]
  applicants: ApplicantRefItem[]
}>()

const emit = defineEmits<{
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

const payerOptions = computed(() => {
  const names = new Map<string, string>()
  for (const { userId, fullName, nis } of props.students) {
    names.set(userId, `${fullName?.trim() || nis} (${nis})`)
  }
  for (const { userId, fullName, registrationNumber } of props.applicants) {
    if (!names.has(userId))
      names.set(userId, `${fullName} (${registrationNumber})`)
  }
  return [
    { value: 'ALL', label: 'Semua Pembayar' },
    ...[...names].map(([value, label]) => ({ value, label })),
  ]
})

const activeFilters = computed(() => [
  ...activeFilter('Pembayar', payerFilter, payerOptions.value),
  ...activeFilter('Tingkat / Kelas', gradeFilter, props.grades ?? []),
  ...activeFilter('Akun Kas', cashAccountFilter, props.cashAccounts),
  ...activeFilter('Status', statusFilter, PAYMENT_STATUS_LABELS),
  ...activeDateRange('Tanggal', dateRange),
])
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
    :active-filters="activeFilters"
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
        :payer-options="payerOptions"
      />
    </template>

    <template #search>
      <SearchInput
        v-model="search"
        label="Cari kuitansi, nama, atau NIS"
      />
    </template>

    <template #empty>
      <DataTableEmpty
        :message="
          activeFilters.length
            ? 'Tidak ada pembayaran yang cocok dengan filter saat ini.'
            : 'Belum ada pembayaran loket yang dicatat.'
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
