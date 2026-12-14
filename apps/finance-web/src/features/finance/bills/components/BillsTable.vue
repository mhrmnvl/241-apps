<script setup lang="ts">
import { Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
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

defineProps<{
  columns: TableColumn<StudentBillItem>[]
  bills: StudentBillItem[]
  isPending: boolean
  totalItems: number
  funds: FundItem[]
  academicYears: AcademicYearRefItem[]
  grades: GradeRefItem[]
  activeFiltersCount: number
}>()

const emit = defineEmits<{
  openFilter: []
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
        inline
      />
    </template>

    <template #header-right>
      <SearchInput
        v-model="search"
        class="sm:w-44"
        label="Cari nomor tagihan atau nama"
      />
    </template>

    <template #mobile-filter>
      <Button
        type="button"
        variant="outline"
        class="relative shrink-0"
        data-testid="bills-mobile-filter"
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
        label="Cari nomor tagihan atau nama"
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
            ? 'Tidak ada tagihan yang cocok dengan filter saat ini.'
            : 'Belum ada tagihan santri atau pendaftar yang diterbitkan.'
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
