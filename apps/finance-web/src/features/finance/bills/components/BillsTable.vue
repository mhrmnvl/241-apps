<script setup lang="ts">
import { computed } from 'vue'
import {
  activeFilter,
  DataTable,
  DataTableEmpty,
  SearchInput,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type {
  AcademicYearRefItem,
  FundItem,
  GradeRefItem,
  StudentBillItem,
  TableColumn,
} from '../../shared/types'
import type { BillSortState } from '../composables/useBills'
import BillFilterFields from './BillFilterFields.vue'
import { BILL_STATUS_LABELS } from '../../shared/config'

const props = defineProps<{
  columns: TableColumn<StudentBillItem>[]
  bills: StudentBillItem[]
  isPending: boolean
  totalItems: number
  funds: FundItem[]
  academicYears: AcademicYearRefItem[]
  grades: GradeRefItem[]
}>()

const emit = defineEmits<{
  resetFilters: []
  rowClick: [row: StudentBillItem]
}>()

const page = defineModel<number>('page', { required: true })
const pageSize = defineModel<number>('pageSize', { required: true })
const sort = defineModel<BillSortState>('sort', { required: true })
const fundFilter = defineModel<string>('fundFilter', { required: true })
const academicYearFilter = defineModel<string>('academicYearFilter', {
  required: true,
})
const gradeFilter = defineModel<string>('gradeFilter', { required: true })
const statusFilter = defineModel<'ALL' | StudentBillItem['status']>(
  'statusFilter',
  { required: true },
)
const overdueOnlyFilter = defineModel<'ALL' | 'OVERDUE'>('overdueOnlyFilter', {
  required: true,
})
const openingBalanceFilter = defineModel<'ALL' | 'OPENING' | 'REGULAR'>(
  'openingBalanceFilter',
  { required: true },
)
const search = defineModel<string>('search', { required: true })

const activeFilters = computed(() => [
  ...activeFilter('Pos Dana', fundFilter, props.funds),
  ...activeFilter('Tahun Ajaran', academicYearFilter, props.academicYears),
  ...activeFilter('Tingkat / Kelas', gradeFilter, props.grades ?? []),
  ...activeFilter('Status', statusFilter, BILL_STATUS_LABELS),
  ...activeFilter('Tunggakan', overdueOnlyFilter, {
    OVERDUE: 'Lewat Jatuh Tempo',
  }),
  ...activeFilter('Jenis Tagihan', openingBalanceFilter, {
    REGULAR: 'Tagihan Reguler',
    OPENING: 'Saldo Awal',
  }),
])
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="bills"
    :is-loading="isPending"
    :total-items="totalItems"
    :page="page"
    :page-size="pageSize"
    :sort="sort"
    item-label="tagihan"
    :active-filters="activeFilters"
    @update:page="page = $event"
    @update:page-size="pageSize = $event"
    @update:sort="sort = $event"
    @row-click="emit('rowClick', $event)"
  >
    <template #filters>
      <BillFilterFields
        v-model:fund-id="fundFilter"
        v-model:academic-year-id="academicYearFilter"
        v-model:grade-id="gradeFilter"
        v-model:status="statusFilter"
        v-model:overdue-only="overdueOnlyFilter"
        v-model:opening-balance="openingBalanceFilter"
        :funds="funds"
        :academic-years="academicYears"
        :grades="grades"
      />
    </template>

    <template #search>
      <SearchInput
        v-model="search"
        label="Cari nomor tagihan atau nama"
      />
    </template>

    <template #empty>
      <DataTableEmpty
        :message="
          activeFilters.length || search
            ? 'Tidak ada tagihan yang cocok dengan filter saat ini.'
            : 'Belum ada tagihan siswa atau pendaftar yang diterbitkan.'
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
